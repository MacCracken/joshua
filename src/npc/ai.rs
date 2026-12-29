//! NPC decisions by language models, through agnosai.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::Arc;
use std::time::Duration;

use agnosai::core::{AgentDefinition, CrewSpec, Task, TaskStatus};
use agnosai::llm::{CacheConfig, CostTracker, HooshClient, ResponseCache};
use agnosai::orchestrator::crew_runner::CrewRunner;
use agnosai::orchestrator::output_validation::{ValidationResult, extract_and_validate};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::Semaphore;
use tokio::task::JoinHandle;
use tracing::{debug, warn};

use super::{MemoryEntry, Npc, NpcAction, NpcId, Perception, ReasoningStrategy};
use crate::blocking::Blocking;
use crate::error::{JoshuaError, Result};
use crate::replay::InputEntry;
use crate::world::World;

/// The kind of the replay inputs that hold an [`AiDecision`].
const INPUT_KIND: &str = "ai.decision";

/// How many of the nearest entities a model is told about.
const MAX_ENTITIES: usize = 20;
/// How many of the latest memories a model is told about.
const MAX_MEMORIES: usize = 20;
/// Longer texts are cut, in characters: memories, and what an NPC says.
const MAX_TEXT: usize = 500;
/// Agnosai cuts longer prompts, and panics if that is in the middle of a character.
const MAX_PROMPT_BYTES: usize = 48_000;

/// Configuration of an [`AiDirector`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiConfig {
    /// URL of a hoosh server, or any other with an OpenAI-compatible API, without `/v1`.
    pub url: String,
    /// How long to wait for a decision, including retries, in milliseconds.
    pub timeout_ms: u64,
    /// How many decisions are asked for at the same time.
    pub max_concurrent: usize,
    /// How many ticks an NPC acts on a decision before it is asked again.
    pub ticks_between: u64,
}

impl AiConfig {
    /// Create a config for a server, with a timeout of 30 s, 4 decisions at a time, and one
    /// per NPC every 60 ticks.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            timeout_ms: 30_000,
            max_concurrent: 4,
            ticks_between: 60,
        }
    }

    /// Set the timeout.
    #[must_use]
    pub fn with_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }

    /// Set how many ticks an NPC acts on a decision.
    #[must_use]
    pub fn with_ticks_between(mut self, ticks: u64) -> Self {
        self.ticks_between = ticks;
        self
    }
}

/// What came out of asking a model.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum AiOutcome {
    /// The NPC does this.
    Act(NpcAction),
    /// There was no usable answer. The NPC waits.
    Failed(String),
}

/// A decision that a model has made for an NPC.
///
/// A model answers when it wants, and differently each time. For a run that can be replayed,
/// record the decisions as inputs with [`to_input`](Self::to_input), and
/// [`apply`](Self::apply) them in the replay instead of asking the model again.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiDecision {
    /// The NPC that the decision is for.
    pub npc_id: NpcId,
    /// The tick of the situation that the model was told about.
    pub asked_at: u64,
    /// What it decided.
    pub outcome: AiOutcome,
    /// The model that answered, if any.
    pub model: Option<String>,
    /// Tokens used, as far as the server reports them.
    pub tokens: u64,
}

impl AiDecision {
    /// The decision as an input for a replay, applied at the given tick.
    pub fn to_input(&self, tick: u64) -> Result<InputEntry> {
        let payload = serde_json::to_value(self).map_err(ai_error)?;
        Ok(InputEntry::new(tick, INPUT_KIND, payload))
    }

    /// Get the decision back from the input of a replay. `None` if it is another kind of input.
    #[must_use]
    pub fn from_input(input: &InputEntry) -> Option<Result<Self>> {
        (input.kind == INPUT_KIND)
            .then(|| serde_json::from_value(input.payload.clone()).map_err(ai_error))
    }

    /// Let the NPC act on the decision in its next tick.
    pub fn apply(&self, npcs: &mut [Npc]) {
        if let AiOutcome::Act(action) = &self.outcome
            && let Some(npc) = npcs.iter_mut().find(|npc| npc.config.id == self.npc_id)
        {
            npc.decide(action.clone());
        }
    }
}

/// Something an NPC has said in [`AiDirector::discuss`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Statement {
    /// Who said it.
    pub npc_id: NpcId,
    /// The name of the NPC.
    pub speaker: String,
    /// What was said.
    pub text: String,
}

struct Answer {
    text: String,
    model: Option<String>,
    tokens: u64,
}

struct Pending {
    asked_at: u64,
    /// Names of the entities in sight, and their IDs.
    visible: Vec<(String, String)>,
    answer: JoinHandle<Result<Answer>>,
}

/// Lets language models decide for NPCs with [`ReasoningStrategy::AiDriven`].
///
/// Each NPC becomes an agnosai agent with its name and personality. The model is told what the
/// NPC sees, feels and remembers, and chooses an [`NpcAction`].
///
/// Models take seconds, and a tick takes milliseconds. [`update`](Self::update) therefore does
/// not wait: it asks in the background, and hands over the decisions as they come in. Without
/// a player who watches, [`decide_now`](Self::decide_now) waits instead.
///
/// ```no_run
/// # use joshua::{Npc, Simulation, npc::ai::{AiConfig, AiDirector}};
/// # fn game(mut sim: Simulation, mut npcs: Vec<Npc>) -> joshua::Result<()> {
/// let mut director = AiDirector::new(AiConfig::new("http://localhost:8088"))?;
/// loop {
///     let tick = sim.tick_count() + 1;
///     let decisions = director.update(&mut npcs, sim.world(), tick)?; // record these
///     for npc in &mut npcs {
///         let action = npc.tick(sim.world(), tick)?;
///         // ...
///     }
///     sim.step()?;
/// }
/// # }
/// ```
pub struct AiDirector {
    config: AiConfig,
    llm: Arc<HooshClient>,
    costs: Arc<CostTracker>,
    cache: Arc<ResponseCache>,
    slots: Arc<Semaphore>,
    pending: BTreeMap<NpcId, Pending>,
    /// When each NPC was asked last.
    asked: BTreeMap<NpcId, u64>,
    #[cfg(feature = "security")]
    guard: Option<crate::security::NpcGuard>,
    blocking: Blocking,
}

impl std::fmt::Debug for AiDirector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AiDirector")
            .field("config", &self.config)
            .field("pending", &self.pending.keys())
            .finish_non_exhaustive()
    }
}

impl AiDirector {
    /// Create a director. Does not connect to the server yet.
    pub fn new(config: AiConfig) -> Result<Self> {
        if config.max_concurrent == 0 || config.timeout_ms == 0 {
            return Err(JoshuaError::InvalidParameter(
                "max_concurrent and timeout_ms of the AI config must be > 0".into(),
            ));
        }
        Ok(Self {
            llm: Arc::new(HooshClient::new(&config.url)),
            costs: Arc::new(CostTracker::new()),
            // Its key does not cover the prompt: one NPC would get the answer for another.
            cache: Arc::new(ResponseCache::new(CacheConfig {
                enabled: false,
                ..CacheConfig::default()
            })),
            slots: Arc::new(Semaphore::new(config.max_concurrent)),
            config,
            pending: BTreeMap::new(),
            asked: BTreeMap::new(),
            #[cfg(feature = "security")]
            guard: None,
            blocking: Blocking::new()?,
        })
    }

    /// Check everything with a guard (requires the `security` feature).
    ///
    /// Models are not told of names and memories that the guard finds suspicious. What it
    /// denies, an NPC does not do: the decision has [failed](AiOutcome::Failed) then.
    #[cfg(feature = "security")]
    #[must_use]
    pub fn with_guard(mut self, guard: crate::security::NpcGuard) -> Self {
        self.guard = Some(guard);
        self
    }

    /// The guard, to look at its log.
    #[cfg(feature = "security")]
    #[must_use]
    pub fn guard(&self) -> Option<&crate::security::NpcGuard> {
        self.guard.as_ref()
    }

    /// A text as a model may read it.
    fn censor(&self, text: &str) -> String {
        #[cfg(feature = "security")]
        if let Some(reason) = self.guard.as_ref().and_then(|g| g.check_text(text)) {
            warn!(reason, "text is kept from the language model");
            return "(something you do not understand)".to_owned();
        }
        shorten(text)
    }

    /// Whether an NPC may do what a model has decided.
    fn permit(&self, npcs: &[Npc], npc_id: NpcId, action: NpcAction) -> Result<NpcAction> {
        #[cfg(feature = "security")]
        if let Some(guard) = &self.guard
            && let Some(npc) = npcs.iter().find(|npc| npc.config.id == npc_id)
            && let crate::security::Verdict::Deny(reason) = guard.check_action(npc, &action)
        {
            return Err(ai_error(format!("the guard has denied it: {reason}")));
        }
        let _ = (npcs, npc_id);
        Ok(action)
    }

    /// Number of decisions that are being waited for.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// What the answers have cost so far in US dollars, by agnosai's price list. Models that it
    /// does not know count as free.
    #[must_use]
    pub fn total_cost_usd(&self) -> f64 {
        self.costs.total_cost()
    }

    /// Hand over decisions that have come in, and ask for new ones where it is time.
    ///
    /// Call this in every tick, before the NPCs are ticked. They act on the decisions right
    /// away; the return value is for recording them.
    ///
    /// Returns an error if the entity of an NPC to be asked is not in the world.
    pub fn update(
        &mut self,
        npcs: &mut [Npc],
        world: &World,
        tick: u64,
    ) -> Result<Vec<AiDecision>> {
        let decisions = self.collect(npcs, false);
        for npc in npcs.iter() {
            let due = self
                .asked
                .get(&npc.config.id)
                .is_none_or(|last| tick.abs_diff(*last) >= self.config.ticks_between);
            if due && !self.pending.contains_key(&npc.config.id) {
                self.ask(npc, world, tick)?;
            }
        }
        Ok(decisions)
    }

    /// Ask for a decision for every AI-driven NPC, and wait for all of them.
    ///
    /// For runs without a player, such as training: the number of ticks between a situation
    /// and the reaction to it does not depend on the speed of the server.
    pub fn decide_now(
        &mut self,
        npcs: &mut [Npc],
        world: &World,
        tick: u64,
    ) -> Result<Vec<AiDecision>> {
        for npc in npcs.iter() {
            if !self.pending.contains_key(&npc.config.id) {
                self.ask(npc, world, tick)?;
            }
        }
        Ok(self.collect(npcs, true))
    }

    fn ask(&mut self, npc: &Npc, world: &World, tick: u64) -> Result<()> {
        let ReasoningStrategy::AiDriven { model } = &npc.strategy else {
            return Ok(());
        };
        let perception = npc.perceive(world, tick)?;
        let mut task = Task::new(self.situation(npc, &perception, world, tick));
        task.expected_output = Some(ANSWER_FORMAT.to_owned());
        task.output_schema = Some(answer_schema());
        let visible = perception
            .visible_entities
            .iter()
            .map(|e| (e.name.clone(), e.entity_id.to_string()))
            .collect();
        let answer = self
            .blocking
            .spawn(self.request(agent_for(npc, model), task));
        self.asked.insert(npc.config.id, tick);
        self.pending.insert(
            npc.config.id,
            Pending {
                asked_at: tick,
                visible,
                answer,
            },
        );
        Ok(())
    }

    /// Take the answers that are there, or wait for all.
    fn collect(&mut self, npcs: &mut [Npc], wait: bool) -> Vec<AiDecision> {
        let ready: Vec<NpcId> = self
            .pending
            .iter()
            .filter(|(_, pending)| wait || pending.answer.is_finished())
            .map(|(id, _)| *id)
            .collect();
        let mut decisions = Vec::with_capacity(ready.len());
        for npc_id in ready {
            let Some(pending) = self.pending.remove(&npc_id) else {
                continue;
            };
            let answer = match self.blocking.run(pending.answer) {
                Ok(answer) => answer,
                Err(e) => Err(ai_error(e)),
            };
            let (model, tokens) = answer
                .as_ref()
                .map(|a| (a.model.clone(), a.tokens))
                .unwrap_or_default();
            let outcome = match answer
                .and_then(|a| parse_action(&a.text, &pending.visible))
                .and_then(|action| self.permit(npcs, npc_id, action))
            {
                Ok(action) => AiOutcome::Act(action),
                Err(e) => {
                    warn!(%npc_id, "no decision: {e}");
                    AiOutcome::Failed(e.to_string())
                }
            };
            let decision = AiDecision {
                npc_id,
                asked_at: pending.asked_at,
                outcome,
                model,
                tokens,
            };
            debug!(?decision, "decision by a language model");
            decision.apply(npcs);
            decisions.push(decision);
        }
        decisions
    }

    /// Let AI-driven NPCs talk about a topic, one after another, and wait until they are done.
    ///
    /// Each of them hears what was said before, and remembers what the others have said. NPCs
    /// with other strategies listen.
    ///
    /// Returns an error as soon as a model does not answer. What was said until then is
    /// remembered.
    pub fn discuss(
        &mut self,
        npcs: &mut [Npc],
        topic: &str,
        rounds: usize,
        tick: u64,
    ) -> Result<Vec<Statement>> {
        let mut statements: Vec<Statement> = Vec::new();
        let speakers = 0..npcs.len();
        for speaker in (0..rounds).flat_map(|_| speakers.clone()) {
            let npc = &npcs[speaker];
            let ReasoningStrategy::AiDriven { model } = &npc.strategy else {
                continue;
            };
            let mut prompt = format!("You are talking with others about this: {topic}\n");
            describe_feelings(npc, &mut prompt);
            for s in &statements {
                let _ = writeln!(prompt, "{}: {}", s.speaker, self.censor(&s.text));
            }
            prompt.push_str("\nSay what you say next, in one or two sentences, and nothing else.");
            let task = Task::new(limit_bytes(prompt, MAX_PROMPT_BYTES));
            let answer = self
                .blocking
                .run(self.request(agent_for(npc, model), task))?;

            let statement = Statement {
                npc_id: npc.config.id,
                speaker: npc.config.name.clone(),
                text: shorten(answer.text.trim()),
            };
            for (i, npc) in npcs.iter_mut().enumerate() {
                npc.memory.push(if i == speaker {
                    MemoryEntry::Acted {
                        tick,
                        action: NpcAction::Speak {
                            message: statement.text.clone(),
                        },
                    }
                } else {
                    MemoryEntry::Received {
                        tick,
                        source: statement.speaker.clone(),
                        content: statement.text.clone(),
                    }
                });
            }
            statements.push(statement);
        }
        Ok(statements)
    }

    /// Tell a model what an NPC knows.
    fn situation(&self, npc: &Npc, perception: &Perception, world: &World, tick: u64) -> String {
        let mut text = format!("It is tick {tick}.\n");
        if let Some(entity) = world.get(npc.entity_id) {
            let [x, y, z] = entity.position;
            let _ = writeln!(text, "You are at x {x:.1}, y {y:.1}, z {z:.1}.");
        }
        describe_feelings(npc, &mut text);

        let mut seen: Vec<_> = perception.visible_entities.iter().collect();
        seen.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        text.push_str(if seen.is_empty() {
            "You see nothing.\n"
        } else {
            "You see:\n"
        });
        for e in seen.iter().take(MAX_ENTITIES) {
            let [x, y, z] = e.position;
            let _ = writeln!(
                text,
                "- {} ({:?}), {:.1} away at x {x:.1}, y {y:.1}, z {z:.1}",
                self.censor(&e.name),
                e.kind,
                e.distance,
            );
        }

        let mut memories: Vec<String> = Vec::new();
        for entry in npc.memory.iter() {
            let memory = match entry {
                // What it sees now is above.
                MemoryEntry::Perceived { .. } => continue,
                MemoryEntry::Acted { action, .. } => match action {
                    NpcAction::Wait | NpcAction::Think => continue,
                    NpcAction::Move { x, y, z } => {
                        format!("You went to x {x:.1}, y {y:.1}, z {z:.1}")
                    }
                    NpcAction::Speak { message } => format!("You said: {}", self.censor(message)),
                    NpcAction::Interact { target } => format!("You used {}", self.censor(target)),
                },
                MemoryEntry::Received {
                    source, content, ..
                } => format!("{} told you: {}", self.censor(source), self.censor(content)),
                MemoryEntry::MoodChanged { description, .. } => self.censor(description),
                MemoryEntry::Custom { kind, payload, .. } => {
                    self.censor(&format!("{kind}: {payload}"))
                }
            };
            if memories.last() != Some(&memory) {
                memories.push(memory);
            }
        }
        if !memories.is_empty() {
            text.push_str("You remember, oldest first:\n");
            for memory in &memories[memories.len().saturating_sub(MAX_MEMORIES)..] {
                let _ = writeln!(text, "- {memory}");
            }
        }
        text.push_str("Decide what you do next.");
        limit_bytes(text, MAX_PROMPT_BYTES)
    }

    /// Have an agent do a task, as a crew of one: that is how agnosai is sure to pick it.
    fn request(
        &self,
        agent: AgentDefinition,
        task: Task,
    ) -> impl Future<Output = Result<Answer>> + Send + 'static {
        let spec = CrewSpec::new(agent.name.clone())
            .with_agents(vec![agent])
            .with_tasks(vec![task]);
        let mut runner = CrewRunner::new(spec)
            .with_llm(self.llm.clone())
            .with_cache(self.cache.clone())
            .with_cost_tracker(self.costs.clone());
        let slots = self.slots.clone();
        let timeout_ms = self.config.timeout_ms;
        async move {
            // Waiting for a free slot does not count.
            let _slot = slots.acquire_owned().await.map_err(ai_error)?;
            let crew = tokio::time::timeout(Duration::from_millis(timeout_ms), runner.run())
                .await
                .map_err(|_| ai_error(format!("no answer within {timeout_ms} ms")))?
                .map_err(ai_error)?;
            let result = crew
                .results
                .into_iter()
                .next()
                .ok_or_else(|| ai_error("the crew has not answered"))?;
            if result.status != TaskStatus::Completed {
                return Err(ai_error(result.output));
            }
            let metadata = &result.metadata;
            Ok(Answer {
                model: metadata
                    .get("model")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                tokens: metadata
                    .get("tokens")
                    .and_then(|t| t["total"].as_u64())
                    .unwrap_or(0),
                text: result.output,
            })
        }
    }
}

fn ai_error(e: impl std::fmt::Display) -> JoshuaError {
    JoshuaError::NpcError(format!("language model: {e}"))
}

fn agent_for(npc: &Npc, model: &str) -> AgentDefinition {
    let mut agent = AgentDefinition::new(
        npc.config.id.to_string(),
        "character in a game",
        "Stay in character, and do what your character would do.",
    )
    .with_name(npc.config.name.clone());
    if !npc.config.personality_prompt.is_empty() {
        agent.backstory = Some(npc.config.personality_prompt.clone());
    }
    // Without one, agnosai picks a model.
    if !model.is_empty() {
        agent.llm_model = Some(model.to_owned());
    }
    agent
}

const ANSWER_FORMAT: &str = r#"One JSON object and nothing else, one of:
{"action": "move", "x": 1.0, "y": 0.0, "z": 2.0}
{"action": "speak", "message": "what you say"}
{"action": "interact", "target": "the name of something you see"}
{"action": "wait"}"#;

fn answer_schema() -> Value {
    json!({
        "type": "object",
        "required": ["action"],
        "properties": {
            "action": { "enum": ["move", "speak", "interact", "wait"] },
            "x": { "type": "number" },
            "y": { "type": "number" },
            "z": { "type": "number" },
            "message": { "type": "string" },
            "target": { "type": "string" },
        },
    })
}

fn describe_feelings(npc: &Npc, text: &mut String) {
    let _ = writeln!(text, "Your mood: {}.", npc.mood_state());
    for (what, relationships) in [("trust", npc.allies()), ("dislike", npc.rivals())] {
        if !relationships.is_empty() {
            let names: Vec<_> = relationships.iter().map(|r| r.target.as_str()).collect();
            let _ = writeln!(text, "You {what}: {}.", shorten(&names.join(", ")));
        }
    }
}

/// Understand the answer of a model.
fn parse_action(answer: &str, visible: &[(String, String)]) -> Result<NpcAction> {
    let (text, validation) = extract_and_validate(answer, &answer_schema());
    if let ValidationResult::Invalid(e) = validation {
        return Err(ai_error(format!("{e} (it was: {})", shorten(answer))));
    }
    let answer: Value = serde_json::from_str(&text).map_err(ai_error)?;
    let missing = |what: &str| ai_error(format!("the answer has no {what}: {answer}"));
    match answer["action"].as_str() {
        Some("move") => {
            let number = |key: &str| answer[key].as_f64().ok_or_else(|| missing(key));
            Ok(NpcAction::Move {
                x: number("x")?,
                y: number("y")?,
                z: number("z")?,
            })
        }
        Some("speak") => {
            let message = answer["message"].as_str().unwrap_or_default().trim();
            if message.is_empty() {
                return Err(missing("message"));
            }
            Ok(NpcAction::Speak {
                message: shorten(message),
            })
        }
        Some("interact") => {
            let name = answer["target"].as_str().ok_or_else(|| missing("target"))?;
            // Models make things up.
            let (_, id) = visible
                .iter()
                .find(|(visible, _)| visible == name)
                .ok_or_else(|| ai_error(format!("'{}' is not in sight", shorten(name))))?;
            Ok(NpcAction::Interact { target: id.clone() })
        }
        Some("wait") => Ok(NpcAction::Wait),
        _ => Err(ai_error(format!("unknown action: {answer}"))),
    }
}

/// Cut a text that is too long, and put it on one line.
fn shorten(text: &str) -> String {
    let mut chars = text.chars();
    let mut short: String = chars
        .by_ref()
        .take(MAX_TEXT)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if chars.next().is_some() {
        short.push('…');
    }
    short
}

fn limit_bytes(mut text: String, max: usize) -> String {
    text.truncate(text.floor_char_boundary(max));
    text
}

#[cfg(test)]
mod tests;
