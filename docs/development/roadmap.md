# Joshua Roadmap

## Completed

- [x] Initial scaffold — error, simulation, NPC, world, replay, editor, scene, script modules
- [x] World module — EntityId, EntityKind, Entity, World with spawn/despawn, spatial queries, snapshots
- [x] Simulation engine — deterministic tick loop, headless mode, time scaling, state machine, metrics
- [x] NPC system — perception, memory ring buffer, reasoning strategies (scripted, rule-based, AI-driven), action pipeline
- [x] Deterministic replay — ReplayRecorder, ReplayPlayer, frame recording, playback, seek, seed verification
- [x] Scene format — TOML scene definition, entity templates, prefab inheritance, spawn into world
- [x] WASM scripting types — ScriptRegistry, ScriptConfig, ScriptHandle, lifecycle events (kavach integration behind feature gate)
- [x] Visual editor types — EditorState, EditorCommand, Selection, undo/redo stack, inspector panels
- [x] Multiplayer types — Session, PlayerInfo, NetMessage, session management (majra integration behind feature gate)
- [x] Engine bridge — EngineBridge trait, EngineConfig, RenderHint, EngineEntityMapping
- [x] Physics bridge — PhysicsBridge trait, RigidBodyDesc, ColliderShape, PhysicsConfig, PhysicsEvent
- [x] kiran integration — KiranBridge (concrete EngineBridge), JoshuaSystem, EntityMap, scene conversion (to/from kiran)
- [x] bhava integration — EmotionalState (6D PAD+ mood), RelationshipGraph, mood triggers, mood contagion, perception-driven emotions
- [x] raasta integration — Navigator (grid pathfinding), NavPath, PathTarget, step_path, NPC path planning
- [x] Tracing instrumentation — simulation start/stop/step, world spawn/despawn, NPC tick/action, scene spawn, replay
- [x] Audit round — #[non_exhaustive] on all public structs, #[must_use] audit, select_action optimization, full cleanliness pass
- [x] Benchmark suite — 13 benchmarks covering world, simulation, NPC, replay, scene operations
- [x] Deterministic RNG — `SimRng` (PCG32), saved with the simulation
- [x] World spatial index — k-d tree, same results as the scan
- [x] jantu integration, first part — instincts and survival state (`CreatureState`)
- [x] CI pipeline — GitHub Actions for fmt, clippy, test, MSRV, audit, deny, doc, coverage
- [x] impetus physics bridge — bodies, collisions with contacts, raycasts, `Simulation::step_physics`
- [x] agnosai integration — `AiDirector`: language models decide for NPCs, and let them talk
- [x] kavach integration — `ScriptRunner`: Lua, WASM and other scripts in a process sandbox
- [x] libro audit trail — signed chain over all frames, verification of replays
- [x] t-ron security — `NpcGuard`: policy, rate limits and injection detection for AI-driven NPCs
- [x] tarang integration — video export of simulations, watching videos
- [x] majra integration — `GameServer` and `GameClient` over TCP
- [x] P(-1) audit — Rust 1.100, current dependencies, byte-for-byte determinism, bug fixes with 35 regression tests (see CHANGELOG)

## Backlog

### Core Systems

- [ ] Simulation tick hooks — user-defined callbacks per tick for game logic (on_tick, on_entity_spawn, on_entity_despawn)
- [ ] Editor undo — `DeleteEntity` does not hold the entity and `SpawnFromTemplate` not the new ID, so neither can be reverted from the command alone

### NPC & AI

- [ ] Carry out actions — `NpcAction::Move` is returned, but the application has to move the entity
- [ ] jantu integration, rest — actions from instincts (`instinct_action` only waits or thinks), swarm behavior, pack hunting, territory
- [ ] bhava personality traits — wire bhava::traits::PersonalityProfile to NPC config, trait-driven mood baselines
- [ ] bhava reasoning — use bhava::reasoning::select_reasoning_strategy for personality-driven action selection
- [ ] Dialogue system — conversation trees, branching dialogue, NPC-to-NPC and NPC-to-player exchanges

### SecureYeoman Integration

- [ ] Game State Adapter — HTTP/WebSocket client pushing joshua World state to SY's /api/v1/simulation/spatial/ endpoints
- [ ] Voice Persona per NPC — map bhava MoodVector to TTS parameters, route to SY's 14-provider voice system
- [ ] NPC Fine-Tuning Pipeline — export NPC interaction logs (memory, mood events, dialogue) to SY training pipeline
- [ ] Experiment Runner — A/B test NPC personality parameters via SY's autoresearch framework

### Engine & Physics

- [ ] Tilting bodies — impetus does not report rotation about X and Y
- [ ] kiran scene round-trip — full bidirectional scene sync including materials, lights, sounds, physics defs
- [ ] kiran input bridge — forward kiran InputState/InputEvent to joshua for player-NPC interaction

### Infrastructure

- [ ] 80%+ test coverage — CI measures it, but nothing checks the number
- [ ] Benchmarks in CI
- [ ] Encrypted multiplayer connections
- [ ] chrono is no longer maintained — needed as long as it is part of bhava's API
- [ ] Examples — basic simulation, NPC demo, replay demo, scene loading, kiran integration example

## Future

- [ ] Training harness — headless batch runs for RL agent training
- [ ] Scenario DSL — declarative scenario definitions
- [ ] Replay analysis — post-hoc analysis of simulation recordings
- [ ] Multi-agent tournaments — competitive evaluation of NPC strategies
- [ ] sharira integration — physical body/form system for NPCs (anatomy, capabilities, appearance)
- [ ] badal integration — weather and atmospheric modeling affecting NPC behavior and world state
- [ ] NavMesh pathfinding — raasta NavMesh/NavMesh3D for complex traversable geometry
- [ ] Crowd simulation — raasta CrowdSimulation + RVO collision avoidance for large NPC groups

## v1.0 Criteria

- Deterministic tick loop with headless mode
- NPC perception + memory + reasoning pipeline
- Replay record/playback with seed verification
- TOML scene format with entity templates
- kiran engine integration
- bhava emotional state + relationships
- raasta grid pathfinding
- 80%+ test coverage
- Benchmark suite with regression tracking
