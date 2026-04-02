# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

### Added

- **World module** — `EntityId`, `EntityKind`, `Entity`, `World` with spawn/despawn, `query_radius`/`query_kind`/`query_tag` spatial queries, `WorldSnapshot` for state capture/restore.
- **Simulation engine** — `Simulation` with deterministic tick loop, `SimulationConfig` (tick rate, seed, time scale, headless mode), state machine (Idle→Running→Paused→Complete), `TickEvent`/`TickResult`, `run_ticks`/`run_to_completion`, `SimulationMetrics`.
- **NPC system** — `Npc` with perception (radius-based entity detection), `NpcMemory` ring buffer, `ReasoningStrategy` (Random, Scripted, RuleBased, AiDriven), `NpcAction` (Move, Speak, Interact, Wait, Think), `Perception`/`PerceivedEntity`.
- **Deterministic replay** — `ReplayRecorder`/`ReplayPlayer`, `FrameRecord`, `InputEntry`, `Recording` with seed verification, seek/rewind, frame-by-frame playback.
- **Scene format** — `SceneDefinition` with TOML parse/serialize, `EntityTemplate` prefab inheritance, `SceneEntity` with tag/property merging, `spawn_into` world population.
- **Script module** — `ScriptRegistry`, `ScriptConfig`, `ScriptHandle`, `ScriptEvent`, `ScriptLanguage` (Wasm, Lua, Custom), lifecycle state tracking.
- **Editor module** — `EditorState` with undo/redo command stack, `EditorCommand` (Select, Move, Rotate, Delete, SpawnFromTemplate), `Selection`, `EditorMode`, `InspectorPanel`.
- **Multiplayer module** — `Session` with player management, `PlayerInfo`, `NetMessage` (join/leave/chat/input/sync), `SessionConfig`, capacity enforcement.
- **Engine bridge** — `EngineBridge` trait, `EngineConfig`, `RenderHint` (Mesh, Sprite, Primitive, Hidden), `EngineEntityMapping`.
- **Physics bridge** — `PhysicsBridge` trait, `RigidBodyDesc`, `ColliderShape` (Sphere, Box, Capsule, ConvexHull, TriMesh), `PhysicsMaterial`, `PhysicsEvent`, `PhysicsConfig`.
- **kiran integration** (`engine` feature) — `KiranBridge` concrete `EngineBridge` impl with bidirectional `EntityMap`, Transform/Name/Tags component sync, `sync_world`/`sync_positions_to_joshua`. `JoshuaSystem` (kiran GameLogic system) stepping joshua simulation per frame. `to_kiran_scene`/`from_kiran_scene` scene format conversion.
- **bhava integration** (`npc` feature) — `EmotionalState` (6D PAD+ mood vector: Joy, Arousal, Dominance, Trust, Interest, Frustration) on every NPC. `RelationshipGraph` with affinity/trust scoring. Perception-driven mood triggers (threat response from projectiles, social emotions from ally/rival NPCs). `apply_mood_contagion` for emotion spread between nearby NPCs. Mood trigger API, relationship recording, ally/rival queries.
- **raasta integration** (`navigation` feature) — `Navigator` grid-based pathfinder with world↔grid coordinate conversion. `NavPath` waypoint sequence with advancement. `PathTarget` (position or entity). `find_path`, `find_path_for_npc`, `step_path`, `next_move` for full NPC path planning.
- **Tracing** — instrumented simulation start/stop/step, world spawn/despawn, NPC tick/action selection, scene spawn_into, replay finish/seek.
- **Builder APIs** — `SimulationConfig::with_*`, `NpcConfig::with_*`, `SceneEntity::with_*`, `SceneDefinition::new`, `PlayerInfo::new`/`with_host` for ergonomic construction of `#[non_exhaustive]` types.
- **Benchmark suite** — 8 criterion benchmarks: `world_spawn_100`, `world_query_radius_1000`, `simulation_step`, `simulation_100_ticks`, `npc_tick`, `world_snapshot_500`, `replay_record_100_frames`, `scene_spawn_100`.
- 153 tests (unit + integration), 0 warnings, all cleanliness checks passing.

### Performance

- `simulation_step`: ~12 ns/tick
- `world_query_radius` (1000 entities): ~5 µs
- `npc_tick` (50 nearby entities): ~8 µs
- `world_snapshot` (500 entities): ~29 µs
- `scene_spawn_100`: ~20 µs

## [0.1.0] - 2026-03-25

### Added

- Initial scaffold — simulation, NPC, world, replay, editor, scene, script modules.
