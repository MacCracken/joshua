use std::fs;
use std::time::Duration;

use serde_json::json;

use super::*;
use crate::npc::NpcAction;

const SH: &str = "sh";

/// A directory of scripts with a runner. `None` if this system cannot isolate scripts.
struct Fixture {
    dir: PathBuf,
    runner: ScriptRunner,
    registry: ScriptRegistry,
}

impl Fixture {
    fn new(name: &str) -> Option<Self> {
        let dir = std::env::temp_dir().join(format!("joshua-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let sh = ScriptLanguage::Custom(SH.into());
        match ScriptRunner::new(&dir) {
            Ok(runner) => Some(Self {
                dir,
                runner: runner.with_interpreter(sh, "sh", &[]).unwrap(),
                registry: ScriptRegistry::new(),
            }),
            Err(e) => {
                eprintln!("skipped: {e}");
                None
            }
        }
    }

    fn add(&mut self, file: &str, code: &str, language: ScriptLanguage) -> ScriptId {
        fs::write(self.dir.join(file), code).unwrap();
        self.registry
            .register(ScriptConfig::new(file, file, language))
    }

    fn add_sh(&mut self, code: &str) -> ScriptId {
        let file = format!("{}.sh", self.registry.count());
        self.add(&file, code, ScriptLanguage::Custom(SH.into()))
    }

    /// Let a script start programs. In some systems, even small ones need more than 16 MiB.
    fn allow_programs(&mut self, id: ScriptId) {
        self.registry.get_mut(id).unwrap().config.memory_limit = 256 * 1024 * 1024;
    }

    fn call(&mut self, id: ScriptId, payload: Value) -> Result<Vec<ScriptEvent>> {
        let call = ScriptCall::new("tick", payload);
        self.runner.call(&mut self.registry, id, &call)
    }

    /// The text that a script prints.
    fn output(&mut self, id: ScriptId) -> String {
        let events = self.call(id, Value::Null).unwrap();
        let text = events.iter().filter_map(|event| match event {
            ScriptEvent::Custom { payload, .. } => payload.as_str(),
            _ => None,
        });
        text.collect::<Vec<_>>().join("\n")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

macro_rules! fixture {
    ($name:expr) => {
        match Fixture::new($name) {
            Some(fixture) => fixture,
            None => return,
        }
    };
}

#[test]
fn script_gets_the_call_and_answers() {
    let mut f = fixture!("answers");
    let id = f.add_sh(
        r#"
        printf '%s\n' "$JOSHUA_EVENT" # the echo of some shells changes backslashes
        echo '{"kind": "action", "payload": {"Speak": {"message": "Halt!"}}}'
        echo just text
        "#,
    );
    // Quotes and backslashes are what a shell would trip over.
    let payload = json!({ "text": r#"it's "$HOME" \ `id` ö"# });
    let events = f.call(id, payload.clone()).unwrap();
    assert_eq!(events.len(), 4, "{events:?}");
    assert!(matches!(events[0], ScriptEvent::Loaded { script_id } if script_id == id));
    let ScriptEvent::Custom {
        kind,
        payload: echoed,
        ..
    } = &events[1]
    else {
        panic!("{events:?}");
    };
    assert_eq!((kind.as_str(), echoed), ("tick", &payload));
    let action = events[2].npc_action().unwrap().unwrap();
    assert!(matches!(action, NpcAction::Speak { message } if message == "Halt!"));
    assert!(matches!(&events[3], ScriptEvent::Custom { kind, .. } if kind == "print"));
    assert!(events[3].npc_action().is_none());

    // The second time, it is loaded already.
    assert_eq!(f.call(id, Value::Null).unwrap().len(), 3);
    let handle = f.registry.get(id).unwrap();
    assert_eq!((handle.call_count, handle.state), (2, ScriptState::Ready));
}

#[test]
fn script_cannot_reach_the_system() {
    let mut f = fixture!("isolated");
    let secret = std::env::temp_dir().join(format!("joshua-secret-{}", std::process::id()));
    fs::write(&secret, "secret").unwrap();
    let id = f.add_sh(&format!(
        r#"
        try() {{ if ( eval "$2" ) >/dev/null 2>&1; then echo "$1: yes"; else echo "$1: no"; fi; }}
        try "read passwords" 'read -r line </etc/passwd'
        try "read files" 'read -r line <{secret}; [ -n "$line" ]'
        try "read processes" 'read -r line </proc/1/cmdline'
        try "write temp" 'echo x >/tmp/joshua-escape'
        try "write scripts" 'echo x >{dir}/new.sh'
        try "network" 'grep -q : /sys/class/net/e*/address'
        try "read programs" 'read -r line </usr/bin/env || true'
        "#,
        secret = secret.display(),
        dir = f.dir.canonicalize().unwrap().display(),
    ));
    let output = f.output(id);
    fs::remove_file(&secret).unwrap();
    assert_eq!(
        output,
        "read passwords: no\nread files: no\nread processes: no\nwrite temp: no\n\
         write scripts: no\nnetwork: no\nread programs: yes"
    );
}

#[test]
fn script_does_not_see_the_environment_of_the_game() {
    let mut f = fixture!("env");
    assert!(std::env::var_os("HOME").is_some());
    let id = f.add_sh("/usr/bin/env");
    f.allow_programs(id);
    let mut names: Vec<_> = f
        .output(id)
        .lines()
        .filter_map(|line| Some(line.split_once('=')?.0.to_owned()))
        .collect();
    names.retain(|n| !["PWD", "SHLVL", "_", "OLDPWD"].contains(&n.as_str()));
    names.sort();
    assert_eq!(names, [EVENT_VARIABLE, "PATH"]);
}

#[test]
fn failing_script_is_not_run_again() {
    let mut f = fixture!("fails");
    let id = f.add_sh("echo broken >&2; exit 3");
    let error = f.call(id, Value::Null).unwrap_err().to_string();
    assert!(error.contains("exit code 3: broken"), "{error}");
    let handle = f.registry.get(id).unwrap();
    assert_eq!(handle.state, ScriptState::Errored);
    assert!(handle.error_message.as_ref().unwrap().contains("broken"));

    assert!(
        f.call(id, Value::Null)
            .unwrap_err()
            .to_string()
            .contains("Errored")
    );
    assert_eq!(f.registry.get(id).unwrap().call_count, 1);

    fs::write(f.dir.join("0.sh"), "exit 0").unwrap();
    f.registry.reset(id).unwrap();
    assert!(f.call(id, Value::Null).is_ok());
}

#[test]
fn slow_script_is_stopped() {
    let mut f = fixture!("slow");
    let id = f.add_sh("while :; do :; done");
    f.registry.get_mut(id).unwrap().config.timeout_ms = 200;
    let start = std::time::Instant::now();
    let error = f.call(id, Value::Null).unwrap_err().to_string();
    assert!(error.contains("longer than 200 ms"), "{error}");
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn nothing_outlives_a_script() {
    let mut f = fixture!("orphans");
    // Would answer after the script has ended.
    let id = f.add_sh("(sleep 0.7; echo late) & echo early");
    f.allow_programs(id);
    let start = std::time::Instant::now();
    assert_eq!(f.output(id), "early");
    assert!(start.elapsed() < Duration::from_millis(600));

    // Does not end when it is asked to.
    let id = f.add_sh("trap '' TERM; while :; do :; done");
    f.registry.get_mut(id).unwrap().config.timeout_ms = 100;
    let error = f.call(id, Value::Null).unwrap_err().to_string();
    assert!(error.contains("longer than"), "{error}");
}

#[test]
fn only_scripts_in_the_directory_are_run() {
    let mut f = fixture!("paths");
    let sh = ScriptLanguage::Custom(SH.into());
    for source in ["../outside.sh", "/bin/true", "missing.sh", "."] {
        let id = f
            .registry
            .register(ScriptConfig::new("x", source, sh.clone()));
        assert!(f.call(id, Value::Null).is_err(), "{source}");
    }
    let id = f.add("x.rb", "", ScriptLanguage::Custom("ruby".into()));
    let error = f.call(id, Value::Null).unwrap_err().to_string();
    assert!(error.contains("no interpreter"), "{error}");
    assert!(ScriptRunner::new("/does/not/exist").is_err());
}

#[test]
fn changed_script_needs_hot_reload() {
    let mut f = fixture!("reload");
    let id = f.add_sh("echo one");
    assert_eq!(f.output(id), "one");

    let change = |f: &Fixture, code: &str, age: u64| {
        let path = f.dir.join("0.sh");
        fs::write(&path, code).unwrap();
        let time = SystemTime::now() + Duration::from_secs(age);
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(time)
            .unwrap();
    };
    change(&f, "echo two", 10);
    let error = f.call(id, Value::Null).unwrap_err().to_string();
    assert!(error.contains("hot reload is off"), "{error}");

    f.registry.reset(id).unwrap();
    f.registry.get_mut(id).unwrap().config.hot_reload = true;
    let events = f.call(id, Value::Null).unwrap();
    assert!(matches!(events[0], ScriptEvent::Reloaded { .. }));
    assert_eq!(f.output(id), "two");
}

#[test]
fn large_calls_are_refused() {
    let mut f = fixture!("large");
    let id = f.add_sh("exit 0");
    assert!(f.call(id, json!("x".repeat(90_000))).is_ok());
    assert!(f.call(id, json!("x".repeat(110_000))).is_err());
}

#[test]
fn memory_limit_is_exact() {
    let mut f = fixture!("limit");
    let id = f.add_sh("ulimit -v; ulimit -H -v");
    assert_eq!(f.output(id), "16384\n16384");
    f.registry.get_mut(id).unwrap().config.memory_limit = 20_000_000; // not a multiple of 1 MiB
    assert_eq!(f.output(id), "19532\n19532");
    f.registry.get_mut(id).unwrap().config.memory_limit = 0;
    assert_eq!(f.output(id), "unlimited\nunlimited");
}

#[test]
fn lua_script_runs_within_its_memory() {
    let mut f = fixture!("lua");
    if !f.runner.supports(&ScriptLanguage::Lua) {
        eprintln!("skipped: lua is not installed");
        return;
    }
    let id = f.add(
        "ok.lua",
        r#"
        local event = os.getenv("JOSHUA_EVENT")
        local tick = tonumber(event:match('"tick":(%d+)'))
        print(string.format('{"kind": "action", "payload": {"Move": {"x": %d, "y": 0, "z": 0}}}', tick * 2))
        "#,
        ScriptLanguage::Lua,
    );
    let events = f.call(id, json!({ "tick": 21 })).unwrap();
    let action = events[1].npc_action().unwrap().unwrap();
    assert!(matches!(action, NpcAction::Move { x, .. } if x == 42.0));

    // The default limit is 16 MiB.
    let hungry = f.add(
        "hungry.lua",
        "local s = string.rep('x', 2^26)",
        ScriptLanguage::Lua,
    );
    let error = f.call(hungry, Value::Null).unwrap_err().to_string();
    assert!(error.contains("not enough memory"), "{error}");
}

#[test]
fn wasm_module_runs_within_its_memory() {
    let mut f = fixture!("wasm");
    if !f.runner.supports(&ScriptLanguage::Wasm) {
        eprintln!("skipped: wasmtime is not installed");
        return;
    }
    let module = |pages: u32| {
        format!(
            r#"(module
              (import "wasi_snapshot_preview1" "fd_write"
                (func $write (param i32 i32 i32 i32) (result i32)))
              (memory (export "memory") {pages})
              (data (i32.const 16) "{{\"kind\":\"action\",\"payload\":\"Think\"}}\n")
              (func (export "_start")
                (i32.store (i32.const 0) (i32.const 16))
                (i32.store (i32.const 4) (i32.const 36))
                (drop (call $write (i32.const 1) (i32.const 0) (i32.const 1) (i32.const 8)))))"#
        )
    };
    let id = f.add("ok.wat", &module(1), ScriptLanguage::Wasm);
    f.registry.get_mut(id).unwrap().config.timeout_ms = 20_000;
    let events = f.call(id, Value::Null).unwrap();
    assert!(matches!(events[1].npc_action(), Some(Ok(NpcAction::Think))));

    // 1024 pages are 64 MiB, and the default limit is 16 MiB.
    let hungry = f.add("hungry.wat", &module(1024), ScriptLanguage::Wasm);
    f.registry.get_mut(hungry).unwrap().config.timeout_ms = 20_000;
    let error = f.call(hungry, Value::Null).unwrap_err().to_string();
    assert!(error.contains("memory"), "{error}");
}
