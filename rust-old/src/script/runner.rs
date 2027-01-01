//! Runs scripts in a kavach sandbox.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use kavach::policy::LandlockRule;
use kavach::{
    Backend, ExecResult, NetworkPolicy, Sandbox, SandboxConfig, SandboxPolicy, SandboxState,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::{debug, warn};

use super::{ScriptConfig, ScriptEvent, ScriptId, ScriptLanguage, ScriptRegistry, ScriptState};
use crate::blocking::Blocking;
use crate::error::{JoshuaError, Result};

/// The environment variable in which a script finds its [`ScriptCall`], as JSON.
pub const EVENT_VARIABLE: &str = "JOSHUA_EVENT";

/// Linux does not pass environment variables of more than 128 KiB.
const MAX_CALL_BYTES: usize = 100 * 1024;

/// How much longer than a script kavach waits, in case that it could not be stopped.
const GRACE_MS: u64 = 5_000;

/// Enough for the threads of a WASM runtime.
const MAX_PROCESSES: u32 = 256;

/// What scripts may read, besides the scripts: programs and libraries, but not `/etc`,
/// `/home`, `/proc` or `/tmp`. Nothing can be written.
const READABLE: [&str; 6] = [
    "/usr",
    "/bin",
    "/lib",
    "/lib64",
    "/etc/ld.so.cache",
    "/dev/urandom",
];

/// Where interpreters are looked up.
const PROGRAM_DIRS: [&str; 3] = ["/usr/bin", "/bin", "/usr/local/bin"];

/// What a script is called for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScriptCall {
    /// Kind tag, such as `tick` or `door_opened`.
    pub kind: String,
    /// Whatever the script needs to know.
    #[serde(default)]
    pub payload: Value,
}

impl ScriptCall {
    /// Create a call.
    #[must_use]
    pub fn new(kind: impl Into<String>, payload: Value) -> Self {
        Self {
            kind: kind.into(),
            payload,
        }
    }
}

/// How to run scripts of a language.
#[derive(Debug, Clone)]
struct Interpreter {
    program: PathBuf,
    args: Vec<String>,
}

/// Runs scripts in a kavach process sandbox, on Linux.
///
/// # What a script gets and gives
///
/// Each call starts the script anew. It finds a [`ScriptCall`] as JSON in the environment
/// variable [`EVENT_VARIABLE`], and answers on its standard output. A line of the form
/// `{"kind": "...", "payload": ...}` becomes a [`ScriptEvent::Custom`], any other line one of
/// the kind `print`. For an action of an NPC, use the kind `action`, see
/// [`ScriptEvent::npc_action`].
///
/// ```lua
/// -- guard.lua
/// print('{"kind": "action", "payload": {"Speak": {"message": "Halt!"}}}')
/// ```
///
/// Lua scripts are run with `lua`, and WASM modules (WASI commands) with `wasmtime`. Both
/// have to be installed. Set up others with [`with_interpreter`](Self::with_interpreter).
///
/// # What a script cannot do
///
/// It can read programs, libraries and the script directory, and nothing else. It cannot write
/// files, use the network, or see the environment of the game. The limits for time and memory
/// in its [`ScriptConfig`] are enforced.
///
/// Kavach only prints a warning if the system does not support one of these protections.
/// `ScriptRunner` tries them out first, and returns an error instead of running scripts
/// without them.
///
/// # Speed
///
/// Starting the sandbox takes about 10 ms, which is most of a tick at 60 Hz. Call scripts for
/// what happens now and then, and not for every NPC in every tick.
///
/// # Determinism
///
/// Whether a script finishes in time depends on the machine, and scripts can use the clock and
/// random numbers. Treat what they return like the input of a player: record it.
#[derive(Debug)]
pub struct ScriptRunner {
    root: PathBuf,
    interpreters: HashMap<ScriptLanguage, Interpreter>,
    /// When each script was modified, as of its last call.
    versions: HashMap<ScriptId, SystemTime>,
    blocking: Blocking,
}

impl ScriptRunner {
    /// Create a runner for the scripts in a directory. Those elsewhere are not run.
    ///
    /// Returns an error if the directory does not exist, or if the system cannot isolate
    /// scripts.
    pub fn new(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().canonicalize()?;
        let mut interpreters = HashMap::new();
        for (language, program) in [
            (ScriptLanguage::Lua, "lua"),
            (ScriptLanguage::Wasm, "wasmtime"),
        ] {
            if let Some(program) = find_program(program) {
                let args = vec![];
                interpreters.insert(language, Interpreter { program, args });
            }
        }
        let runner = Self {
            root,
            interpreters,
            versions: HashMap::new(),
            blocking: Blocking::new()?,
        };
        runner.check_isolation()?;
        Ok(runner)
    }

    /// Set the program that runs scripts of a language, and the arguments that come before the
    /// path of the script.
    ///
    /// Returns an error if the program is not found in the usual directories. It can also be an
    /// absolute path.
    pub fn with_interpreter(
        mut self,
        language: ScriptLanguage,
        program: &str,
        args: &[&str],
    ) -> Result<Self> {
        let program = find_program(program)
            .ok_or_else(|| script_error(format!("program '{program}' not found")))?;
        let args = args.iter().map(|arg| (*arg).to_owned()).collect();
        self.interpreters
            .insert(language, Interpreter { program, args });
        Ok(self)
    }

    /// Whether scripts of a language can be run.
    #[must_use]
    pub fn supports(&self, language: &ScriptLanguage) -> bool {
        self.interpreters.contains_key(language)
    }

    /// Call a script, and wait until it is done.
    ///
    /// Returns what it has answered, after a [`ScriptEvent::Loaded`] or
    /// [`ScriptEvent::Reloaded`] if this version of it is run for the first time.
    ///
    /// Returns an error if the script is not [`Ready`](ScriptState::Ready), fails, takes too
    /// long, or has changed although [`hot_reload`](ScriptConfig::hot_reload) is off. It is
    /// [`Errored`](ScriptState::Errored) then, and is not run again until
    /// [`ScriptRegistry::reset`].
    pub fn call(
        &mut self,
        registry: &mut ScriptRegistry,
        id: ScriptId,
        call: &ScriptCall,
    ) -> Result<Vec<ScriptEvent>> {
        let handle = registry
            .get_mut(id)
            .ok_or_else(|| script_error(format!("script {id} not found")))?;
        if handle.state != ScriptState::Ready {
            return Err(script_error(format!(
                "script '{}' is {:?}",
                handle.config.name, handle.state
            )));
        }
        handle.state = ScriptState::Running;
        handle.call_count += 1;

        let result = self.run(&handle.config, call);
        match &result {
            Ok(_) => handle.state = ScriptState::Ready,
            Err(e) => {
                warn!(script = %handle.config.name, "script failed: {e}");
                registry.mark_error(id, &e.to_string())?;
            }
        }
        result
    }

    fn run(&mut self, config: &ScriptConfig, call: &ScriptCall) -> Result<Vec<ScriptEvent>> {
        let script = self.root.join(&config.source).canonicalize()?;
        if !script.starts_with(&self.root) {
            return Err(script_error(format!(
                "'{}' is not in the script directory",
                config.source
            )));
        }
        let metadata = script.metadata()?;
        if !metadata.is_file() {
            return Err(script_error(format!("'{}' is not a file", config.source)));
        }
        let mut events = Vec::new();
        let modified = metadata.modified()?;
        match self.versions.get(&config.id) {
            None => events.push(ScriptEvent::Loaded {
                script_id: config.id,
            }),
            Some(known) if *known == modified => {}
            Some(_) if config.hot_reload => events.push(ScriptEvent::Reloaded {
                script_id: config.id,
            }),
            Some(_) => {
                return Err(script_error(
                    "the script has changed, and hot reload is off",
                ));
            }
        }

        let interpreter = self.interpreters.get(&config.language).ok_or_else(|| {
            script_error(format!("there is no interpreter for {:?}", config.language))
        })?;
        let mut command = vec![path_str(&interpreter.program)?];
        let mut memory_limit = (config.memory_limit > 0).then_some(config.memory_limit);
        if config.language == ScriptLanguage::Wasm && interpreter.args.is_empty() {
            command.extend(["run", "-C", "cache=n", "--env", EVENT_VARIABLE].map(String::from));
            // A WASM runtime reserves far more address space than the module may use.
            if let Some(bytes) = memory_limit.take() {
                command.extend(["-W".into(), format!("max-memory-size={bytes}")]);
            }
        }
        command.extend(interpreter.args.iter().cloned());
        command.push(path_str(&script)?);

        let event = serde_json::to_string(call).map_err(script_error)?;
        let readable = [interpreter.program.as_path()];
        let result = self.exec(&command, &event, config.timeout_ms, memory_limit, &readable)?;
        if result.timed_out {
            return Err(script_error(format!(
                "took longer than {} ms",
                config.timeout_ms
            )));
        }
        if result.exit_code != 0 {
            let message: String = result.stderr.trim().chars().take(500).collect();
            return Err(script_error(format!(
                "exit code {}: {message}",
                result.exit_code
            )));
        }
        self.versions.insert(config.id, modified);
        debug!(script = %config.name, call = %call.kind, ms = result.duration_ms, "script called");
        events.extend(
            result
                .stdout
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(|line| parse_line(config.id, line)),
        );
        Ok(events)
    }

    /// Run a command in the sandbox. Fails if a protection could not be applied.
    fn exec(
        &self,
        command: &[String],
        event: &str,
        timeout_ms: u64,
        memory_limit: Option<u64>,
        also_readable: &[&Path],
    ) -> Result<ExecResult> {
        if event.len() > MAX_CALL_BYTES || event.contains('\0') {
            return Err(script_error(format!(
                "the call is larger than {MAX_CALL_BYTES} bytes"
            )));
        }
        let mut landlock_rules = Vec::new();
        for path in READABLE
            .iter()
            .map(Path::new)
            .chain([self.root.as_path()])
            .chain(also_readable.iter().copied())
            .filter(|path| path.exists())
        {
            landlock_rules.push(LandlockRule {
                path: path_str(path)?,
                access: "ro".into(),
            });
        }
        landlock_rules.push(LandlockRule {
            path: "/dev/null".into(),
            access: "rw".into(),
        });
        let config = SandboxConfig::builder()
            .backend(Backend::Process)
            .timeout_ms(timeout_ms.saturating_add(GRACE_MS))
            .policy(SandboxPolicy {
                landlock_rules,
                network: NetworkPolicy::default(),
                // Not the memory limit: it would count for `env` and `timeout`, too. Where
                // those are parts of one large program, as in Ubuntu 26.04, they need more
                // than most scripts.
                max_pids: Some(MAX_PROCESSES),
                ..SandboxPolicy::basic()
            })
            .build();

        // Kavach passes on the environment and the standard input of the game. It also creates
        // a PID namespace without being in it: the first process that is started becomes its
        // init, and without one, nothing can start threads. Let `timeout` be that process.
        // When it ends, the kernel ends everything the script has started.
        let mut words: Vec<String> = [
            "/bin/sh",
            "-c",
            r#""$@" </dev/null; exit $?"#,
            "sh",
            "/usr/bin/env",
            "-i",
            "PATH=/usr/bin:/bin",
        ]
        .map(String::from)
        .into();
        words.push(format!("{EVENT_VARIABLE}={event}"));
        let seconds = format!("{}.{:03}", timeout_ms / 1000, timeout_ms % 1000);
        words.extend(["/usr/bin/timeout", "-k", "0.5", &seconds].map(String::from));
        if let Some(bytes) = memory_limit {
            // If the limit cannot be set, the script is not run. The shell would also leave
            // variables behind.
            let limit = r#"unset PWD OLDPWD SHLVL; ulimit -v "$0" && exec "$@""#;
            words.extend(["/bin/sh", "-c", limit].map(String::from));
            words.push(bytes.div_ceil(1024).to_string());
        }
        words.extend(command.iter().cloned());
        let line = words.iter().map(|w| quote(w)).collect::<Vec<_>>().join(" ");

        let result = self.blocking.run(async {
            let mut sandbox = Sandbox::create(config).await?;
            sandbox.transition(SandboxState::Running)?;
            sandbox.exec(&line).await
        });
        let mut result = result.map_err(script_error)?;
        // What `timeout` returns if the script has ended when asked to, or was killed.
        result.timed_out |=
            result.duration_ms >= timeout_ms && matches!(result.exit_code, 124 | 137);
        // This is how kavach reports that it went on without a protection.
        match result.stderr.lines().find(|l| l.starts_with("kavach: ")) {
            Some(warning) => Err(script_error(format!("not isolated: {warning}"))),
            None => Ok(result),
        }
    }

    /// Try whether the system can isolate scripts.
    fn check_isolation(&self) -> Result<()> {
        let found = kavach::backend::capabilities::cached_capabilities();
        for (available, name) in [
            (found.seccomp_available, "seccomp"),
            (found.landlock_available, "Landlock"),
            (found.namespaces_available, "user namespaces"),
        ] {
            if !available {
                return Err(script_error(format!(
                    "this system cannot isolate scripts: it has no {name}"
                )));
            }
        }
        // Everyone may read this file, except in the sandbox.
        let probe = r#"(: </etc/passwd) 2>/dev/null && echo open || echo closed"#;
        let command = ["/bin/sh", "-c", probe].map(String::from);
        let result = self.exec(&command, "", 10_000, None, &[])?;
        if result.stdout.trim() == "closed" {
            Ok(())
        } else {
            Err(script_error(format!(
                "this system cannot isolate scripts: {} {}",
                result.stdout.trim(),
                result.stderr.trim()
            )))
        }
    }
}

fn parse_line(script_id: ScriptId, line: &str) -> ScriptEvent {
    let (kind, payload) = match serde_json::from_str::<ScriptCall>(line) {
        Ok(answer) => (answer.kind, answer.payload),
        Err(_) => ("print".to_owned(), Value::String(line.to_owned())),
    };
    ScriptEvent::Custom {
        script_id,
        kind,
        payload,
    }
}

fn find_program(name: &str) -> Option<PathBuf> {
    if name.starts_with('/') {
        return Path::new(name).is_file().then(|| name.into());
    }
    PROGRAM_DIRS
        .iter()
        .map(|dir| Path::new(dir).join(name))
        .find(|path| path.is_file())
}

fn path_str(path: &Path) -> Result<String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| script_error(format!("path {} is not UTF-8", path.display())))
}

/// Quote a word for kavach, which splits commands like a shell.
fn quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

fn script_error(e: impl std::fmt::Display) -> JoshuaError {
    JoshuaError::ScriptError(e.to_string())
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
