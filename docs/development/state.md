# joshua — Current State

> Refreshed with every phase. `CLAUDE.md` is preferences, process and procedures (durable); this file is **state** (volatile).

**Last updated**: 2027-01-01, after phase 6.3: **NPCs find their way around walls**, and M6 is done

## Version

**0.2.0** is the last release in Rust: tag `0.2.0`, commit `21e9d77`, 2027-01-01. Its code is frozen in `rust-old/` and can also be read with
`git show 0.2.0:src/…`. The port will be released as **1.0.0** ([plan](joshua-port-plan.md), D3). Until the maintainer changes `VERSION`, it says 0.2.0.

## The port

| Phase | State |
|---|---|
| **0.1 Freeze** | **done** 2027-01-01: the Rust code is in `rust-old/`, every file as it was |
| **0.2 Scaffold** | **done** 2027-01-01: manifest, gates, CI for three targets, `CLAUDE.md`, decisions 0001 to 0004 |
| **0.3 Probes** | **done** 2027-01-01: all seven are answered ([report](probes.md)) |
| **0.4 Oracle and ledger** | **done** 2027-01-01: 29 references by two methods, and a [ledger](ledger.md) of 347 tests, 542 items and 18 benchmarks |
| **0.5 Sweep for conflicts** | **done** 2027-01-01: C1 to C20 in the [register](conflicts.md). The maintainer has decided all that change what a game does |
| **1.1** Errors, IDs, random numbers, logging, settings | **done** 2027-01-01 |
| **1.2** JSON, on bayan | **done** 2027-01-01 |
| **2.1** The world | **done** 2027-01-01 |
| **3.1** The simulation | **done** 2027-01-01 |
| **3.2** Recordings and their player | **done** 2027-01-01 |
| **4.1** NPCs | **done** 2027-01-01 |
| **4.2** Scenes in TOML, CYML and JSON | **done** 2027-01-01 |
| **4.3** Scenes are written as TOML and CYML | waits for the pin: bayan can do it since 1.11.12 (K12), and the cyrius after 6.8.8 is to have that |
| **5.1** The editor | **done** 2027-01-01 |
| **6.1** Feelings, relationships, contagion | **done** 2027-01-01, on bhava 3.2.2 |
| **6.2** Creatures | **done** 2027-01-01, on jantu 2.2.0 |
| **6.3** Navigation | **done** 2027-01-01, on raasta 2.1.1 |
| **7.1** Physics | next |
| the rest of M7, and M8 to M10 | not started |

The [ledger](ledger.md) has 223 of 347 tests, 308 of 542 public items and 15 of 18 benchmarks. What is there is in `dist/joshua.cyr`, `dist/joshua-feelings.cyr`, `dist/joshua-creatures.cyr` and `dist/joshua-navigation.cyr`, which a program can include. Their heads say 0.2.0, as `VERSION` does.

| File in `src/` | What it is |
|---|---|
| `text.cyr` | texts of a limited length, without memory of their own |
| `error.cyr` | `JoshuaError`: a code, and a text that says what is wrong |
| `setting.cyr` | the decimal that a setting stands for |
| `json.cyr` | joshua's types as JSON, on bayan: each field is there, once, and of its kind ([0005](../adr/0005-bayan-reads-and-writes-json.md)). What people write can leave out what has a default, and no word is passed over |
| `rng.cyr` | `JoshuaRng`: a stream of tyche's, and what is made of its draws |
| `ids.cyr` | `JoshuaEntityId` and `JoshuaNpcId` |
| `log.cyr` | `JOSHUA_LOG`, and what joshua tells, only with `-D JOSHUA_LOGGING` |
| `reach.cyr` | who is within a radius, exactly: hisab's distance, and abaco at the edge |
| `pair.cyr` | numbers with some 106 bits, and how long a tick is |
| `clock.cyr` | the time after so many ticks, to the nearest f64 |
| `entity.cyr` | `JoshuaEntity`: its kind, place, tags and properties, and its JSON |
| `world.cyr` | `JoshuaWorld` and `JoshuaSnapshot`: the order of spawning, searches, JSON |
| `action.cyr` | `JoshuaNpcAction`: what an NPC does in a tick |
| `event.cyr` | `JoshuaTickEvent` and `JoshuaPhysicsEvent`: what happens in a tick |
| `simulation.cyr` | `JoshuaSimulation`: states, ticks, events, IDs and random numbers, metrics, JSON |
| `replay.cyr` | `JoshuaReplayRecorder`, `JoshuaRecording`, `JoshuaReplayPlayer`: what each tick has brought, with its inputs |
| `grid.cyr` | the nearest point of a grid, exactly |
| `walk.cyr` | where somebody is who walks along points, after each tick and to the nearest f64 |
| `memory.cyr` | `JoshuaNpcMemory` and `JoshuaMemoryEntry`: what an NPC remembers |
| `strategy.cyr` | `JoshuaReasoningStrategy` and `JoshuaNpcRule`: scripts, rules, and decisions from outside |
| `npc.cyr` | `JoshuaNpc`: seeing, deciding, acting, and the tick of all NPCs |
| `scene.cyr` | `JoshuaSceneDefinition`: templates and entities from TOML, CYML or JSON, and spawning them |
| `editor.cyr` | `JoshuaEditorState`, `JoshuaEditorCommand`, `JoshuaSelection`: what an editor for scenes consists of |
| `scene_editor.cyr` | `JoshuaSceneEditor`: changes a scene by commands, with undo and redo |
| **`joshua-feelings`** | |
| `fade.cyr` | what time does to a mood: the exact rest of it after any number of ticks, and how much it grows |
| `feelings.cyr` | what an NPC feels and whom it knows, on bhava: what happens to it, who is in sight, JSON |
| `contagion.cyr` | moods that spread, whose shares are added up exactly |
| **`joshua-creatures`** | |
| `drive.cyr` | drives that go by time, and never drift |
| `flight.cyr` | where who flees goes, and who wanders |
| `creature.cyr` | `JoshuaCreature`: what an animal wants and does, on jantu, and its JSON |
| **`joshua-navigation`** | |
| `cells.cyr` | which cell a place is in, and where the middle of a cell is, as the decimals say |
| `path.cyr` | `JoshuaNavPath` and `JoshuaPathTarget`: a way with its length, walking along it, JSON |
| `navigator.cyr` | `JoshuaNavigator`: a grid in the world, on raasta, the ways over it, and its JSON |

## Checks after phase 6.3

On cyrius 6.7.24, with hisab 3.6.2, abaco 2.11.0, tyche 1.2.4, bhava 3.2.2, jantu 2.2.0 and raasta 2.1.1:

- `scripts/gates.sh` passes, and nothing is skipped.
- Thirty-four suites with 2,116 checks. They print the same on x86_64 Linux, with checked bounds, on aarch64 (qemu) and on Windows (wine), and so do the answers to the oracle.
- The oracle has 32 references, and the port answers 27 of them: 10,100 calls in the gate, none wrong. By hand 36,000 calls for random numbers and 12,000 each for the time and for the grid, up to the ends of what an f64 holds, none wrong. 6,900 more on grids, all exactly between two points or right beside that, neither.
- A simulation is saved after 150 ticks of chance. The loaded one has the same 200 ticks after that, to the last byte, and so has a copy.
- 250 simulations are played by calls in any order, and held to the rules of the states. Each is saved now and then, and saved texts with a few wrong bytes are refused, or taken and saved as the same again. This found that a clock with a
  scale such as 1/3 had no time at tick 0.
- 20,000 walks by hand, from 10⁻³⁰⁰ to 10³⁰⁰ and with many at a tie between two f64s: every place is the nearest one. 200,000 pairs at the edge of a short radius: every decision is the exact one.
- Eight NPCs are sent around, pushed and given other speeds by chance. Saved and loaded in every tick, they go on as the original, to the last byte. 120 games are played twice, the second time with the list of NPCs turned around: nobody notices.
- A run of 100 ticks is recorded with its inputs. A new simulation with these inputs gives the same recording, to the last byte. 1,500 recordings by chance, with gaps and with mistakes, are played against a plain list of their ticks.
- 1,500 scenes by chance are written as JSON, TOML and CYML, and mean the same. Each is spawned as the simplest rules say. Of 18,000 files with a few wrong bytes each is refused with words, or is a scene that can be saved and loaded.
- A yard with two guards runs 100 ticks with arrows that come and go by chance. Two runs are the same to the last byte, a run that is saved and loaded in the middle as well, and all targets agree on them.
- The scene in the [guide](../guides/scenes.md), in TOML and in CYML, is read from there and is the same one.
- 260 scenes are edited by chance, in 11,700 moves, against a record of how all looked after each step. Undoing and doing again lead to exactly these, also when the editor is saved and loaded in between. Saved texts with a few wrong bytes
  are refused with words, or are editors that go back and forth.
- Undoing and doing again work with every allocation refused, also that of the table in which a world finds its entities.
- By hand 32,000 more calls for feelings, among them 24,000 for moods that spread: every number is the nearest f64.
- A village of eight, who like or dislike each other while arrows fly, is saved after 150 ticks. With the NPCs that were loaded the next 150 are the same, to the last bit, and on all targets.
- 60 games by chance are played twice, the second time with the list of NPCs turned around and one of them saved and loaded after each tick: nobody feels anything else. By hand 1,000 more.
- By hand 32,000 calls for creatures, from 10⁻²⁷⁰ to 10²⁷⁰ where there are places in them: drives, where who flees and wanders goes, and whether they keep going, none wrong.
- By hand 70,000 calls for navigation, half of them at the edges of cells of any size and a hair beside them, none wrong.
- On 400 maps by chance there is a way exactly where a flood gets from cell to cell. It leads over open cells, cuts no corner, and is the same after the map was saved and loaded. By hand 9,000 more.
- Five deer live in the woods for 30 seconds, with a wolf. Saved after half of it, with the simulation, the NPCs and the creatures, and loaded again, it is the same life, to the last bit, and on all targets.
- 80 games with creatures by chance are played twice, the second time with one of them saved and loaded after each tick. After each tick they are held to the rules: who flees moves, and who rests doesn't. By hand 1,800 more.
- All memory is given back, also when any single block is refused, and nothing has changed then. For feelings, creatures and navigation a suite does that with each step.
- Four programs in projects of their own use `dist/joshua.cyr` with hisab, abaco and tyche, `dist/joshua-feelings.cyr` with bhava, `dist/joshua-creatures.cyr` with jantu, and `dist/joshua-navigation.cyr` with raasta, on all three targets, and on x86_64 with logging.
- `scripts/gates_faults.py` plants 105 faults in the gates, and `scripts/oracle/faults.py` 45 in the oracle. Each is noticed.
- CI passed on all three targets up to `97b2203`, which has all of phase 6.2.

Programs are built with their dead code until the pin reaches cyrius 6.8.1: 6.7.24 refuses to take it out of one with abaco (`[build] dce`).

## Speed

Measured on the maintainer's machine, x86_64, while it was very busy (a load of 34 on 16 cores). On a quiet one the numbers of phase 1.1 were half of these. `cyrius bench tests/foundation.bcyr`, the average of three runs; 0.2.0 has no benchmarks
for these.

| | ns | | ns |
|---|---:|---|---:|
| a draw | 13 | an ID of a seed | 38 |
| a number from 0 to 1 | 16 | a random ID | 1,032 |
| a number of a range | 78 | the text of an ID | 228 |
| a normal number | 360 | a setting of 0.1, of 1/60 | 389, 2,610 |
| an error with its text | 211 | one that nobody wants to read | 20 |

JSON, on bayan: a generator is saved in 2.4 µs and loaded in 3.0, and an ID is loaded in 2.6.

The simulation and recordings (`tests/simulation.bcyr`, `tests/replay.bcyr`, `tests/npc.bcyr`, `tests/scene.bcyr`, `tests/scene_editor.bcyr`), the best of three runs, against the last numbers in `rust-old/bench-history.csv`:

| Benchmark | joshua | Rust | |
|---|---:|---:|---:|
| `simulation_step` | 112 ns | 17 ns | × 6.6 |
| `simulation_100_ticks` | 22 µs | 2.8 µs | × 7.9 |
| a tick in which somebody comes and goes | 2.3 µs | | |
| a tick with a scale of 1/3, whose time abaco works out | 13 µs | | |
| saving and loading 500 entities | 8.4 ms | | |
| `replay_record_100_frames` | 18 µs | 3.7 µs | × 4.9 |
| the next frame of a player | 31 ns | | |
| saving and loading 10,000 frames | 64 ms | | |
| `npc_tick` | 3.8 µs | 2.4 µs | × 1.5 |
| `tick_100_npcs` | 1.5 ms | 0.27 ms | × 5.4 |
| 100 NPCs set off at once | 2.4 ms | | |
| 100 NPCs that something else moves in every tick | 7.7 ms | | |
| `scene_spawn_100` | 179 µs | 31 µs | × 5.7 |
| 100 NPCs of a template come into a simulation | 475 µs | | |
| reading 100 entities from TOML, CYML, JSON | 1.8, 1.9, 1.9 ms | | |
| `editor_delete_undo_1000` | 2.5 µs | 39 µs | 15 times as fast |
| moving one of 1,000, and back | 3.4 µs | | |
| deleting all 1,000, and back; moving them on a grid, and back | 2.5, 7.5 ms | | |
| opening a scene of 1,000, and getting it back | 1.5, 0.8 ms | | |
| loading an editor with 1,000 entities and 500 steps | 28 ms | | |

Feelings (`tests/feelings/feelings.bcyr`), a hundred NPCs who each see some 28 others. 0.2.0 has no benchmarks for these:

| Benchmark | joshua |
|---|---:|
| a tick of 100 NPCs, without feelings | 0.26 ms |
| the same, and they feel: all are strangers | 0.54 ms |
| all know each other | 2.6 ms |
| and there are 20 arrows | 2.9 ms |
| a tick in which the moods of 100 who know each other spread | 2.2 ms |
| `joshua_npc_stimulate` | 3.4 µs |
| saving and loading an NPC with feelings | 117 µs |

Who knows a hundred others is looked up by the names, and bhava looks at one after the other (K20). With ten that takes 0.2 µs, and with a hundred 1.

Creatures (`tests/creatures/creatures.bcyr`), a hundred of them who each see some 28 others. 0.2.0 has no benchmarks for these, either:

| Benchmark | joshua |
|---|---:|
| a tick of 100 NPCs, without creatures | 0.25 ms |
| and with creatures that want nothing | 0.72 ms |
| 100 that graze; 100 that flee from five wolves | 1.2, 0.94 ms |
| the tick in which all 100 begin to flee | 7.1 ms |
| saving and loading a creature | 93 µs |

A creature that needs a new place to go to asks abaco, which takes some 60 µs. It does so every few seconds.

Ways (`tests/navigation/navigation.bcyr`), on a machine with other work, so these are rather too long than too short. 0.2.0 has no benchmarks for them:

| Benchmark | joshua |
|---|---:|
| a way of 8 cells on a map of 100 × 100 | 14 µs |
| one across that map; one that winds through all of it | 0.11, 2.8 ms |
| 100 NPCs that all look for a way in one tick | 7.4 ms |
| a way on a map of 1000 × 1000 | 99 ms |
| a map of 100 × 100, saved and loaded | 16 ms |

`tick_100_npcs` is a crowd in which many stand exactly at the edge of each other's sight. An NPC that sets off asks abaco, which takes some 20 µs; the ticks after that don't. One that something else pushes in every tick, such as physics, sets off anew each
time: for crowds of those, steps with pairs of f64s in ganita (K8) would help.

A scene asks the system once for all its random IDs. One by one they took 100 µs more. More than half of the time of reading a scene is bayan's.

The world against Rust 0.2.0, whose numbers are the last ones in `rust-old/bench-history.csv`, from the same machine. joshua's are the best of three runs while it was very busy (a load of 27 on 16 cores), so they are more on the high side:

| Benchmark | joshua | Rust | |
|---|---:|---:|---:|
| `world_spawn_100` | 221 µs | 31 µs | × 7.1 |
| `world_despawn_1000` | 636 µs | 139 µs | × 4.6 |
| `world_query_radius_1000` | 22 µs | 4.4 µs | × 4.9 |
| `world_query_radius_10000` | 169 µs | 38 µs | × 4.4 |
| `world_query_radius_indexed_1000` | 48 µs | 7.8 µs | × 6.2 |
| `world_query_radius_indexed_10000` | 39 µs | 6.5 µs | × 6.0 |
| `world_rebuild_index_10000` | 7.1 ms | 3.2 ms | × 2.2 |
| `world_snapshot_500` | 297 µs | 55 µs | × 5.4 |

## Waiting for others

K1 to K3, K6 and K7 in the plan's [ledger](joshua-port-plan.md#7-upstream-ledger) are filed in kavach, t-ron and impetus, K10 in hisab, K20 in bhava, K13, K16 and K18 in cyrius, and K17 in kiran. The maintainer says when they are repaired. None holds up M0 to M7.

**Repaired, and to come with the pin**: K8 and K19 in ganita 1.6.1 and 1.6.2, and K9 and K12 in bayan 1.11.12. K11 is repaired in bhava 3.2.2, which joshua uses. The cyrius after 6.8.8 is to have both. Then scenes can be written as TOML and CYML (4.3), and an error can say the line of a wrong field. K6 and K8 need a
conversation with the maintainer before joshua builds on them.
