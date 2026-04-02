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
- [x] Benchmark suite — 8 benchmarks covering world, simulation, NPC, replay, scene operations

## Backlog

### Core Systems

- [ ] Simulation tick hooks — user-defined callbacks per tick for game logic (on_tick, on_entity_spawn, on_entity_despawn)
- [ ] Deterministic RNG — seed-driven Pcg32 integrated into Simulation for reproducible randomness
- [ ] World spatial index — upgrade brute-force query_radius to hisab's SpatialHash or KdTree for large worlds

### NPC & AI

- [ ] agnosai integration — wire AiDriven reasoning strategy to agnosai's provider-agnostic LLM calls
- [ ] jantu integration — creature instincts (hunger, fear, aggression), survival states, swarm behavior, pack hunting, territory
- [ ] bhava personality traits — wire bhava::traits::PersonalityProfile to NPC config, trait-driven mood baselines
- [ ] bhava reasoning — use bhava::reasoning::select_reasoning_strategy for personality-driven action selection
- [ ] Dialogue system — conversation trees, branching dialogue, NPC-to-NPC and NPC-to-player exchanges

### SecureYeoman Integration

- [ ] Game State Adapter — HTTP/WebSocket client pushing joshua World state to SY's /api/v1/simulation/spatial/ endpoints
- [ ] Voice Persona per NPC — map bhava MoodVector to TTS parameters, route to SY's 14-provider voice system
- [ ] NPC Fine-Tuning Pipeline — export NPC interaction logs (memory, mood events, dialogue) to SY training pipeline
- [ ] Experiment Runner — A/B test NPC personality parameters via SY's autoresearch framework

### Engine & Physics

- [ ] impetus physics bridge — concrete PhysicsBridge impl using impetus::PhysicsWorld, body/collider sync
- [ ] kiran scene round-trip — full bidirectional scene sync including materials, lights, sounds, physics defs
- [ ] kiran input bridge — forward kiran InputState/InputEvent to joshua for player-NPC interaction

### Infrastructure

- [ ] 80%+ test coverage
- [ ] CI pipeline — GitHub Actions for fmt, clippy, test, bench, audit, deny, doc
- [ ] Examples — basic simulation, NPC demo, replay demo, scene loading, kiran integration example

## Future

- [ ] Training harness — headless batch runs for RL agent training
- [ ] Scenario DSL — declarative scenario definitions
- [ ] Replay analysis — post-hoc analysis of simulation recordings
- [ ] Multi-agent tournaments — competitive evaluation of NPC strategies
- [ ] Video export — simulation recording to video via tarang
- [ ] sharira integration — physical body/form system for NPCs (anatomy, capabilities, appearance)
- [ ] badal integration — weather and atmospheric modeling affecting NPC behavior and world state
- [ ] libro audit trail — cryptographic audit chain for simulation events, tamper-proof replay verification
- [ ] t-ron security — MCP tool call auditing and injection detection for AI-driven NPCs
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
