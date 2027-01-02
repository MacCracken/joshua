# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

### Added

- **bundle** — `dist/joshua.cyr`, the Cyrius library in one file. So far it has what follows here; the rest of 0.2.0 comes phase by phase.
- **errors** — `JoshuaError`: a code and a text that says what is wrong, in a record that takes no memory of its own. The ten kinds of 0.2.0, and one for when there is no memory.
- **ids** — `JoshuaEntityId` and `JoshuaNpcId`, random ones and those of a seed, which are the same as in 0.2.0.
- **rng** — `JoshuaRng`, a stream of tyche's. Whatever is made of its draws is the same on every platform, and a range never returns its upper end. The numbers of a seed are others than those of `SimRng`.
- **settings** — a setting such as a cell of 0.1 is read as the decimal that is written.
- **logging** — `joshua_log_init` and `JOSHUA_LOG`, in programs that are compiled with `-D JOSHUA_LOGGING`.
- **json** — IDs are saved and loaded in the shape of 0.2.0, and generators as their one number: `joshua_rng_to_json`, `joshua_rng_from_json`, and the same for `joshua_entity_id_` and `joshua_npc_id_`. bayan reads and writes the JSON. A field that is missing, there twice or of another kind is refused by its name.
- **world** — entities with their kinds, places, tags and properties; the world that keeps them in the order of spawning; who is within a radius, with hisab's k-d tree and without; snapshots; and all of it as JSON in the shape of 0.2.0. A radius is the decimal that is written: who stands 5.6 away is within 5.6. Saving a place that is no number is an error, and so is a property nested more than 120 levels deep, which could be saved and not loaded.
- **simulation** — `JoshuaSimulation`: the tick loop with its states, the time, the events of each tick, IDs and random numbers of a seed, and metrics. The time is the nearest f64 to the exact one after any number of ticks. A simulation that is saved in the middle goes on to the same bytes as the original, on every target.
- **npc** — `JoshuaNpc`: NPCs that see and hear, remember, and act by a script, by rules, or as a game decides; `joshua_simulation_tick_npcs` for the tick of all of them, with ways around obstacles by a function of the game's. An NPC is where the exact way puts it after any number of ticks, arrives in the exact tick, and goes on in the same bits after it was saved.
- **scene** — `JoshuaSceneDefinition`: who and what is there when a game begins, in TOML or in CYML, whose texts are the personalities ([guide](docs/guides/scenes.md)), and as JSON in the shape of 0.2.0. `joshua_simulation_load_scene` loads all of it or nothing, with IDs that are the same in every run. A word that joshua doesn't know is a mistake, and not passed over. Writing TOML and CYML follows with a cyrius that has bayan 1.11.12.
- **editor** — `JoshuaSceneEditor`: opens a scene, changes it by commands, undoes and does them again exactly, and gives the scene back. `JoshuaEditorState` has the mode, the selection, the grid and the commands for a user interface. On a grid of 0.1 places snap to the decimals, and a selection that is moved keeps its arrangement. Deleting one of 1,000 entities and undoing it takes 2.5 µs, and took 39 µs in 0.2.0.
- **feelings** — `dist/joshua-feelings.cyr`, a second bundle, on bhava 3.2.2: NPCs have moods that fade, grow by whom they see, and spread among those who know each other, and relationships ([guide](docs/guides/feelings.md)). A mood is the exact one after any number of ticks, goes by the time of the simulation at any tick rate, and doesn't depend on the order of the NPCs. An NPC that is saved feels the same when it is loaded. Without the bundle NPCs feel nothing, and need no bhava.
- **navigation** — `dist/joshua-navigation.cyr`, a fourth bundle, on raasta 2.1.1: ways around obstacles ([guide](docs/guides/navigation.md)). NPCs walk around closed cells with `joshua_simulation_tick_npcs_on` and `joshua_navigator_route`. A path begins where the NPC stands, ends exactly at its goal, and knows how long it is. Ground can cost more, and a navigator is saved with its walls.
- **creatures** — `dist/joshua-creatures.cyr`, a third bundle, on jantu 2.2.0: NPCs that live by their instincts ([guide](docs/guides/creatures.md)). They eat, drink, rest, seek company, look at what is new, and flee, fight or freeze. Drives go by the time of the simulation at any tick rate, without any drift. A creature that is saved goes on in the same bits. What it can't get to it leaves out for a while, and the game hears once of what it begins.
- **npc** — `joshua_npc_go_on_with`, for a decision that goes on: the same as in the tick before is no new beginning. `joshua_entity_id_from_text` reads the target of an action.
- **entities** — `joshua_entity_set_id`, for an entity with the ID of `joshua_simulation_next_entity_id`; `joshua_entity_same`.
- **replay** — `JoshuaReplayRecorder`, `JoshuaRecording` and `JoshuaReplayPlayer`: what each tick has brought, with its inputs, to be played, searched, saved and loaded. The inputs of a recording give the same run again, to the last byte. Recordings have version 2, and what contradicts itself is refused.
- **events** — `JoshuaTickEvent` for who comes and goes, what an NPC begins (`JoshuaNpcAction`), what happens in physics (`JoshuaPhysicsEvent`), and what a game wants to tell. All are JSON in the shape of 0.2.0.

### Changed

- **port** — `main` is being ported to Cyrius. The Rust code of 0.2.0 is frozen in `rust-old/`, and `src/` starts anew. Migration: whoever uses the Rust crate from git has to name the tag `0.2.0`.
- **gates** — `scripts/gates.sh` is every check there is, and CI runs it on x86_64 Linux, aarch64 Linux and Windows. `scripts/gates_faults.py` plants faults to see whether they are caught.
- **ci** — runs on versions of Ubuntu by their number, and no longer on `ubuntu-latest`, which changed under 0.2.0 and broke its tests.
- **oracle** — the right values of every function that computes a number, by two methods that share no code ([guide](docs/guides/oracle.md)).
- **conflicts** — where 0.2.0 gives something else than exact mathematics or its own documentation, with both values ([register](docs/development/conflicts.md)).
- **ledger** — every test, public item and benchmark of 0.2.0 that is ported, and by what ([ledger](docs/development/ledger.md)).
- **probes** — `scripts/probes/` and `scripts/port-fit.py` ask the libraries below what the port has to know, and [the report](docs/development/probes.md) has the answers.
- **docs** — decision records, among them [what is different from Rust](docs/adr/0002-differences-from-rust.md) and [what belongs to joshua and what to kiran](docs/adr/0004-joshua-beside-kiran.md).

## [0.2.0] - 2027-01-01

The last release in Rust. joshua is being ported to Cyrius, and 1.0.0 will be the first release of the port: see the [port plan](docs/development/joshua-port-plan.md).

### Breaking

- **toolchain** — the minimum supported Rust version is 1.100, as kiran 1.1, bhava 2.1, raasta 1.1 and jantu 1.2 need it. It was 1.89.
- **simulation** — `Simulation::rng` returns joshua's own `SimRng` instead of `hisab::Pcg32`, whose state cannot be saved. Migration: it has the same methods and gives the same numbers; only code that names the type has to change. `next_f32` differs slightly, because hisab's could return 1.
- **simulation** — `run_ticks` and `run_to_completion` return an error if the simulation is idle or paused. They used to do nothing and report success. Migration: call `start` or `resume` first.
- **world** — a `World` is saved as a list of entities, not as a map. The old format is still read, but older versions cannot read the new one.
- **world** — `query_radius_indexed` scans all entities if there is no current index. It used to find nothing. Migration: none, unless you relied on that.
- **scene** — `spawn_into` returns an error for scenes with two templates of the same name, positions or rotations that are not finite, or a bad perception radius. Migration: check with `SceneDefinition::validate`.
- **replay** — `ReplayRecorder::finish`, and loading a `Recording`, return an error if the frames are not in ascending order after the initial snapshot. Loading also checks the format version and the frame count.
- **multiplayer** — `Session::add_player` returns an error for a player who is already in the session, for a second host, and after the session has ended. The first used to replace the player.
- **npc** — a `Scripted` NPC starts with its first action. It used to start with the second.
- **npc** — an NPC only remembers changes: other entities in sight, or another action. It used to remember both in every tick, so that its memory reached back for a second. Migration: none, unless you count the entries.

### Added

#### Integrations

These features used to pull in a crate that no code used.

- **physics** (impetus) — `ImpetusBridge` simulates rigid bodies with spheres, boxes, capsules and convex hulls, reports collisions with contact point and normal, and casts rays. `Simulation::step_physics` runs it for a tick and emits `TickEvent::Physics`. `RigidBodyDesc` has a position, a rotation and `rotation_locked`. Impetus reports rotation about Z only, and does not collide triangle meshes: those are refused.
- **npc** (agnosai) — `AiDirector` lets language models decide for NPCs with the `AiDriven` strategy, which used to wait forever. It works in the background, and `AiDecision` can be recorded and replayed without a model. `discuss` lets NPCs talk with each other.
- **sandbox** (kavach) — `ScriptRunner` runs Lua, WASM and other scripts without access to files, network or the environment, and within their limits for time and memory. It refuses to run on a system that cannot enforce this. Linux only.
- **audit** (libro) — `AuditTrail` records a run in a chain of hashes, signs it with Ed25519, and says at which tick a recording was changed.
- **media** (tarang) — `VideoRecorder` films a simulation from above as an MP4 file. `VideoReader` decodes videos, and `watch` finds their scenes.
- **multiplayer** (majra) — `GameServer` and `GameClient` connect a session over TCP. The server checks passwords, senders, sizes and rates, and removes players who do not answer. The connection is not encrypted.
- **security** (t-ron) — `NpcGuard` checks what AI-driven NPCs do against a policy, and keeps prompt injections from the models. `AiDirector::with_guard` puts it to use.

#### NPCs and editor

These parts used to be types without behavior.

- **npc** — `Simulation::tick_npcs` lets NPCs act: they walk at their new `speed` until they arrive, face where they go, and hear what others say. Scripts go on when the NPC has arrived. `tick_npcs_on` finds the way around obstacles, with `Navigator::route` or another function. `Npc::walk` and `destination`.
- **creature** — `CreatureState::act` turns instincts into actions: creatures look for entities with the tags `food` and `water`, flee from those with the tag `threat`, projectiles and rivals, or fight or freeze, and rest, explore and seek company. `instinct_action`, which only waited or thought, is deprecated.
- **editor** — `SceneEditor` opens a scene, runs commands on it, undoes and redoes them exactly, and gives the scene back. New commands: `ToggleSelection`, `UpdateEntity`, `SetNpc` and `Group`. `EditorState::snap`.

#### Core

- **npc** — `Npc::decide` sets the next action of an NPC from outside.
- **script** — `ScriptRegistry::reset` makes a script ready again after an error.
- **error** — `JoshuaError` has variants for audit, media, network and security errors.
- **simulation** — `spawn`, `despawn` and `emit` fill `TickResult::events`, which was always empty.
- **simulation** — `load_scene` applies a scene's seed, spawns its entities and returns its NPCs. The seed used to be ignored.
- **scene** — `spawn_npcs` returns NPCs with the reasoning strategies of the scene, which `spawn_into` drops. `validate` checks a scene.
- **Reproducible IDs** — `Simulation::next_entity_id`, `EntityId::from_seed` and `NpcId::from_seed`. Random IDs made every run different.
- **npc** — `Npc::with_tick_secs` sets the tick length, so that emotions fade at the right pace.
- **multiplayer** — `Session::join` checks the password, which nothing did before. `Session::without_password` is a copy to send to players.
- **navigation** — `Navigator::try_new` returns an error for unusable arguments. `Navigator` can be cloned and saved.
- **world** — `World::reserve`, and a `World` can be collected from entities.
- **Constructors** — for types that other crates could not create: `NpcRule`, `SceneNpcConfig`, `EntityTemplate`, `InputEntry`, `FrameRecord`, `RigidBodyDesc`, `EngineEntityMapping`, `NavPath`, and `ScriptConfig` for any language.
- **Tests** — `tests/regressions.rs` has 35 tests for what the audit found. All of them fail on the code before it. `tests/determinism.rs` compares runs byte by byte.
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
- **Benchmark suite** — 19 criterion benchmarks, among them `world_spawn_100`, `world_query_radius_1000`, `simulation_step`, `simulation_100_ticks`, `npc_tick`, `world_snapshot_500`, `replay_record_100_frames`, `scene_spawn_100`.
- 361 tests (unit, integration and documentation), one of which is only run by hand: it writes a video to look at. `tests/everything.rs` uses scripts, physics, replay, audit and video in one simulation, twice, with the same result.

### Changed

- **deps** — kiran 1.1.0 from its git tag, as it is not on crates.io. bhava 2.1, impetus 1.4, jantu 1.2, libro 0.92, raasta 1.1, toml 1.2 and criterion 0.8. chrono, which is no longer maintained, is only pulled in by the `npc` feature.
- **engine** — `JoshuaSystem` syncs entities between joshua and kiran, as it said it would. It creates kiran entities for joshua entities that have none. One run is still one tick; the documentation now says so.
- **engine** — rotations are synced to kiran when they change in joshua.
- **navigation** — a path ends exactly at the goal, not at the center of its cell.
- **multiplayer** — the debug output of a session does not show its password.
- **deps** — impetus is used with its 3D backend, and kavach without its WASM backend, which does not return what a module prints and needs a wasmtime with known vulnerabilities. New: tokio, blake3, ed25519-dalek, getrandom and openh264, for the features that need them.
- **ci** — the MSRV job uses the minimum version. `rust-toolchain.toml` made it use stable. Lints and tests also run without features.
- **deny.toml** — a local `cargo deny check` covers optional dependencies, as CI already did. Their licenses are allowed: AGPL-3.0 (kavach, libro), MPL-2.0 and CDLA-Permissive-2.0.
- **bench-history.csv** — is a CSV file with the time and commit of each run.

### Fixed

#### Determinism
- **world** — entities were iterated, queried and saved in a random order that differed in every process. They now keep the order in which they were spawned.
- **simulation** — a loaded simulation started over with the random numbers of seed 0.
- **npc** — with bhava 2.1, the wall clock would have decided how emotions fade.
- Numbers could change by a rounding error each time they were loaded from JSON.
- Properties and metadata were saved in random order.

#### Simulation and world
- **simulation** — `max_ticks` of 0 ran one tick, and `run_to_completion` left the simulation running.
- **simulation** — an invalid configuration was accepted when loading.
- **simulation** — rounding errors added up in `sim_time`.
- **simulation** — `SimulationMetrics::npc_count` counted inactive NPCs.
- **world** — `query_radius_indexed` returned outdated results after a move through `get_mut` or `entities_mut`, and wrong ones far from the origin.
- **world** — a negative radius worked like a positive one.
- **world** — `move_entity` accepted NaN.
- **replay** — recordings that do not start at tick 1 returned the wrong frames.
- **scene** — a scene with an unknown template left the entities before the mistake in the world.

#### NPCs
- **npc** — emotions never faded.
- **npc** — mood contagion affected the wrong NPCs if one of them had no entity.
- **npc** — of several rules with the same priority, the last one won instead of the first.
- **npc** — a memory with a capacity of 0 kept one entry.
- **creature** — drives grew with the number of ticks instead of time, and creatures started out afraid without a reason.
- **creature** — a threat calmed down a creature whose fear was above 0.8.
- **creature** — `set_drive` ignored instincts that the creature did not have yet.
- **navigation** — positions up to one cell outside of the lower edges, and NaN, counted as inside the grid.

#### Integration
- **sandbox** — the memory limit of a script counts for the script alone. It also counted for `env` and `timeout`, which joshua starts before it. In Ubuntu 26.04 these are parts of one program of 12 MB that needs more than the default limit of 16 MiB, so no script ran there. The limit is now exact to 1 KiB, not to 1 MiB.
- **engine** — `from_kiran_scene` lost positions, tags, prefabs and child entities. `to_kiran_scene` lost the entity kind.
- **engine** — syncing positions back from kiran rounded those that kiran had not changed.
- **engine** — mapping an entity again left the old mapping behind.
- **logging** — `try_init` panicked if there already was a `tracing` subscriber.

### Performance

Before and after the audit, both with Rust 1.101. The fastest of many single runs, as the machine was busy:

| | Before | After | |
|---|---|---|---|
| Spawn 1000 entities | 489 µs | 78.6 µs | −84% |
| Despawn 1000 entities | 67.2 µs | 79.6 µs | +18% |
| `query_radius`, 1000 entities | 3.28 µs | 2.79 µs | −15% |
| `query_radius`, 10,000 entities | 40.6 µs | 25.8 µs | −36% |
| `query_radius_indexed`, 1000 entities | 7.05 µs | 3.77 µs | −47% |
| `query_radius_indexed`, 10,000 entities | 5.17 µs | 3.28 µs | −36% |
| Spawn a scene of 100 entities | 19.6 µs | 16.8 µs | −14% |
| `World::snapshot`, 1000 entities | 36.3 µs | 31.4 µs | −13% |
| `Npc::tick`, 26 entities nearby | 8.4 µs | 2.5 µs | −70% |

Despawning got slower because it keeps the order of the other entities. `Npc::tick` got
faster because the NPC does not write down what it knows already.

The new integrations, on the same busy machine:

- `tick_100_npcs`: 0.27 ms for 100 NPCs that see each other and walk
- `editor_delete_undo_1000`: 40 µs, to delete an entity of 1000 and bring it back
- `physics_step_100_bodies`: 0.88 ms, including the sync in both directions
- `audit_1000_frames`: 1.6 ms, so 1.6 µs per frame
- `video_frame_720p`: 18 ms, to draw and encode it
- `script_call`: 10.6 ms, most of which is starting the sandbox

The rows of 2027-01-01 in `bench-history.csv` were recorded while other work kept the machine busy (a load of about 30). They are about twice as high as the older rows, and the code is not the reason. Side by side on that day, `217a15a` from before the audit against this version, medians of three runs:

- `world_spawn_100`: 33.0 µs before, 31.0 µs now
- `world_query_radius_1000`: 5.76 µs before, 4.34 µs now
- `npc_tick`: 14.4 µs before, 2.47 µs now
- `world_snapshot_500`: 52.3 µs before, 52.4 µs now
- `scene_spawn_100`: 31.6 µs before, 31.3 µs now

Earlier numbers, from another run:

- `simulation_step`: ~12 ns/tick
- `world_query_radius` (1000 entities): ~5 µs
- `npc_tick` (50 nearby entities): ~8 µs
- `world_snapshot` (500 entities): ~29 µs
- `scene_spawn_100`: ~20 µs

## [0.1.0] - 2026-03-25

### Added

- Initial scaffold — simulation, NPC, world, replay, editor, scene, script modules.
