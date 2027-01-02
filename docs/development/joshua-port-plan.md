# joshua Rust → Cyrius port plan

> **ACCEPTED, 2027-01-01**: D1 and D2 (§0.2) are the maintainer's own, and they took D3 to D14 (§0.3) as proposed. The port
> began the same day, with phase 0.1. Where it stands is in [`state.md`](state.md).
>
> It follows the house port method (`docs/development/planning/port-method.md` in agnosticos) and the plan of
> [kiran](https://github.com/MacCracken/kiran/blob/main/docs/development/kiran-port-plan.md), which joshua sits on.
>
> **Two references, each with its own job:**
> - **Features** come from the last Rust release, read as text: functions, types, defaults, limits, check order, tests.
> - **Correct values** come from exact arithmetic and cited sources, never from what Rust printed.

| Thing | Value | Source |
|---|---|---|
| Rust source | joshua **0.2.0**, tag `0.2.0`, `21e9d77` (D8). Its `src/` is that of `3d7880a`, but for the memory limit of scripts. **8,114** lines of library code without tests, comments and blanks; 7,116 without video | counted 2027-01-01 |
| Public surface | 348 functions and methods, 74 structs, 23 enums, 2 traits (`EngineBridge`, `PhysicsBridge`); 86 types with serde derives | pattern counts, same day |
| Rust tests | 361: 277 unit, 76 integration, 8 doc tests. 13 of them need video, and one of these is only run by hand | `cargo test --all-features`, 2027-01-01: 360 passed, 1 ignored |
| Benchmarks | 19 criterion benches in 2 files | `benches/` |
| Number formats | f64 in world, simulation, NPCs, navigation and physics; f32 for feelings and drives | `src/` |
| Dependencies | hisab, and 11 optional AGNOS crates. All are in Cyrius but tarang (§1) | `Cargo.toml`, `~/Repos` |
| Dependents | none found in `~/Repos`. kiran keeps its `rust-old/` until salai and joshua have moved | kiran `state.md`, row 69 |
| Toolchain | cyrius **6.7.24** | `cyrius --version` |
| Target | joshua **1.0.0** in Cyrius (D3) | this document |

---

## 0. Decisions

### 0.1 Carried from the sibling ports

- **The tagged Rust release is the last one.** A defect is fixed in the port, never in Rust.
- **No Rust in the tooling**, and no golden value that is "what Rust printed".
- **Everything ports.** An item leaves 1.0.0 only for a written reason.
- **Three targets at every milestone**, with the same bits: x86_64 ELF, x86_64 PE (wine), aarch64 (qemu).
- **Range edges are swept inside each milestone**, not in an audit afterwards.
- **A gap in a dependency** gets an issue in its repository and a row in §7. Nobody goes around it without talking to the maintainer first ([0005](../adr/0005-bayan-reads-and-writes-json.md)).
- **Performance is measured, not gated.**
- **The maintainer does all git**, moves the pin of cyrius, and decides when `VERSION` changes.

### 0.2 Decided by the maintainer

| # | Decision | Word of |
|---|---|---|
| **D1** | **Video comes after v1.** tarang is ported once drishti has reached its own v1. The `media` feature (998 lines, 11 unit tests) waits for that and holds up nothing else. | 2027-01-01 |
| **D2** | **A limit of cyrius 6.7.24 is not a limit of joshua.** It may be gone in a later version. Limits are written down with the version they were measured on and measured again when the pin moves. None removes a feature or decides how bundles are split. The limit on source size is known and will be repaired. | 2027-01-01 |
| **D15** | **Random numbers come from tyche.** joshua's own generator went in 3.1, before simulations were saved for the first time: the maintainer had tyche and garjan repaired first (K14, K15). tyche's normal numbers take the place of joshua's. The same seed then gives another run than in 0.2.0, which no promise stands against (D12). | 2027-01-01 |
| **D16** | **joshua's core stands on abaco as well as on hisab.** Where somebody stands exactly at the edge of a radius, which counts as the decimal that is written, no f64 tells whether they are within it. abaco's exact evaluator does, by its public call. Walking, cells and the clock can use it, too. | 2027-01-01 |
| **D17** | **A file that says something joshua never writes is refused**, with an error that says what. That holds for every type that is saved, and each case goes into the register without a question. The maintainer had decided so three times (C24, C27, C28). | 2027-01-01 |

### 0.3 Accepted by the maintainer, 2027-01-01 ("Accept all")

The first five change what gets built, so they matter most.

| # | Question | Accepted | Not chosen, and why |
|---|---|---|---|
| **D3** | Version | **1.0.0**, as the port method has it for a 0.x crate. The v1.0 criteria in the [roadmap](roadmap.md) hold for it | 2.0.0, as the siblings that had a Rust 1.x |
| **D4** | What asks the language models | **hoosh's client bundle**, as in kiran. joshua uses agnosai for crews of one agent with one task; the prompt, the checks and the conversation are joshua's own code. `AiDirector` keeps its calls, so agnosai can go behind it later | **agnosai 2.9.1**, as today. It compiles together with all the rest (§2.2), and has the retries, the price list and the check of an answer's form, which we would write ourselves. But for a crew of one it needs seven other libraries, and doesn't compile for Windows yet (K3). Crews of several agents would be the reason to take it |
| **D5** | Lua and other scripts | **WASM in the first script phase**, on Linux and Windows. **Lua stays in scope** and comes as soon as kavach can be told to allow it (K1): 3.14.11 refuses to start `lua`, `sh`, `python` and others by name | WASM only. Or renaming the interpreter so that kavach doesn't notice: that defeats its guard |
| **D6** | Where Rust's numbers are wrong | **Accuracy wins**, with kiran's limit: 1 ulp of the exact result in the format it is stored in. Whatever changes behaviour, and not only digits, is shown to the maintainer with both values first (§3) | Reproduce the defect and file it for later, as the port method says. kiran's rule is newer, and the two run in one program |
| **D7** | joshua beside kiran 2 | **joshua keeps its own world** and runs without kiran. Since 2.0.0 kiran also has scripts, questions to language models, drives, walking and a network. joshua's are kept: they can be replayed, and work headless. An ADR draws the line, so that neither grows into the other | Build on kiran's: a simulation would then need the engine |
| D8 | The last Rust release | Tag today's code as **0.2.0**. The code speaks of "files from 0.1.0" as something older, and the changelog is still under "Unreleased" | Tag it 0.1.0 |
| D9 | Roadmap items that are open | **After the port**: tick hooks, dialogue, personality traits and the rest are written once, in Cyrius | Before it: they would be written twice |
| D10 | Feelings | bhava's **f64** bundle, as in kiran. Drives stay f32, on the jantu bundle that kiran uses | f32 as in Rust: it can't be in one program with kiran's feelings |
| D11 | Physics | **impetus in 3D.** Bodies turn freely, where Rust reports only the turn about Z | Keep the limit, for parity |
| D12 | Files | Saved simulations, recordings and scenes keep their JSON and TOML shapes; scenes may also be CYML. Files of the Rust version are not promised to load. Audit trails start anew: BLAKE3 is in none of the libraries here, so digests become SHA-256, which libro uses | Promise to read old files: nobody has any that we know of |
| D13 | Network | TCP on majra, as today, with threads in the place of tokio | kiran's UDP network, which is bound to kiran's world |
| D14 | Names | `joshua_*`, `Joshua*`, `JOSHUA_*`, private `_joshua_*`. Unused in every `.cyr` under `~/Repos` | — |

---

## 1. What has to be ready

**Nothing.** The last Rust release is tagged (D8), and every dependency of 1.0.0 is released on cyrius 6.7.24.

| Used for | Rust crate | Cyrius, 2027-01-01 |
|---|---|---|
| vectors, k-d tree | hisab 1.4 | hisab 3.6.2 |
| engine | kiran 1.1.0 | kiran 2.0.2 (2.0.3 is being worked on) |
| physics | impetus 1.4 | impetus 2.1.1, bundle `impetus-3d` |
| feelings | bhava 2.1 | bhava 3.2.2, bundle `bhava-f64` |
| language models | agnosai 1.1 | hoosh 3.0.7, bundle `hoosh-client` (D4) |
| creatures | jantu 1.2 | jantu 2.2.0 |
| navigation | raasta 1.1 | raasta 2.1.1 |
| multiplayer | majra 1.0.4 | majra 2.13.5, the full bundle: `majra-relay` has no heartbeats and no rate limits |
| scripts | kavach 1.0.1 | kavach 3.14.11, bundle `kavach-wasm`; `kavach-confine` for Lua (D5) |
| audit | libro 0.92, blake3, ed25519-dalek | libro 2.15.0, with sigil 3.14.10 and patra 1.17.3 |
| guard | t-ron 0.90 | t-ron 2.2.6, with libro's three and bote 3.9.0 |
| **video, after v1** | tarang 1, openh264 | **tarang is still Rust 1.0.0**; drishti is at 0.11.7 |

uuid, serde, toml, tracing, chrono and tokio go away. What takes their place is in §2.1.

---

## 2. What is different in Cyrius

### 2.1 Language

| Rust | Cyrius |
|---|---|
| Feature flags, and fields of `Npc` that exist only with one | Bundles (§4). The core calls feelings, creatures and the guard through handlers that they register, so that it needs none of them |
| `EngineBridge`, `PhysicsBridge`, `kiran::System` | `dyn` traits; `kiran_scheduler_add` |
| `Result<T, JoshuaError>` with 10 variants | `Result` with a joshua error code, and a text that names what is wrong |
| serde derives on 86 types | bayan reads and writes, and joshua checks the fields of its types ([0005](../adr/0005-bayan-reads-and-writes-json.md)). What the compiler generates can't write IDs and free JSON in serde's shape, and reads a missing action as a walk to (0, 0, 0) ([P5](probes.md#p5--json)) |
| `toml` | bayan reads TOML and CYML. Since 1.11.12 it writes them as well (K12), and `to_toml` waits for a cyrius that has it |
| `Uuid::new_v4`, seeded UUIDs | ours: 16 bytes, their text, and the same seeded ones |
| tokio, for scripts, models and the network | threads; the clients of hoosh, majra and kavach block |
| chrono timestamps for bhava | bhava's own time, set from the simulation's |
| `tracing`, `JOSHUA_LOG` | sakshi |

### 2.2 How much fits in one program, on 6.7.24

Measured on 2027-01-01 with `scripts/port-fit.py`: an empty program around the bundles and all that they call. cyrius 6.7.24
takes 25.2 MB (24 MiB) of source. **By D2 these are measurements and not rules. They are taken again when the pin moves.**

| Bundles | Source | Result |
|---|---|---|
| each feature alone | 8.1 to 12.0 MB | compiles on x86_64 |
| **all of joshua 1.0.0**: engine, physics, feelings, creatures, navigation, network, models, scripts, guard, audit | 18.8 MB | compiles |
| engine, physics, feelings, creatures, navigation, with kiran's rendering and audio | 21.8 MB | compiles, 10.4 MB |
| the same with network and models | 26.1 MB | refused for its size. Known, and to be repaired in cyrius |
| all of joshua 1.0.0, with agnosai in the place of hoosh's client (D4) | 24.5 MB | compiles, 9.7 MB |
| bhava in f32 and in f64 | 11.1 MB | refused: both define the same names. So all of a program uses one of them (D10) |

On aarch64 every feature compiles. On Windows all but the guard do (K2), and agnosai doesn't (K3). That bundles compile does not say that they work: this is for §5.

---

## 3. Accuracy

**The limit** is kiran's (D6): every number joshua computes is within 1 ulp of the exact result in the format it is stored in, state counts after any
number of ticks, and a decision is the one the exact value gives. Steps of impetus are impetus's. For them the gate is the same bits on
three targets.

**One thing gets better by itself.** Rust takes `ln`, `cos`, `atan2` and `asin` from the platform, so the same seed promises the same run on one
platform only. With ganita's correctly rounded functions it does on all three.

### 3.1 Conflicts known so far

They are in the [register](conflicts.md), C1 to C22, with both values for each. Phase 0.5 has looked for them with the oracle, by 0.2.0's own formulas and by reading. The Rust code was not run.

---

## 4. Bundles

| Bundle | From | Needs |
|---|---|---|
| `joshua` (core) | `error`, `rng`, `world`, `simulation`, `replay`, `npc`, `scene`, `editor`; the plain types of `script`, `multiplayer`, `physics`, `engine` | hisab, abaco, tyche |
| `joshua-feelings` | the bhava part of `npc` | core, bhava-f64 |
| `joshua-creatures` | `creature` | core, jantu. Rivals count as threats when `joshua-feelings` is there |
| `joshua-navigation` | `navigation` | core, raasta |
| `joshua-physics` | `physics::ImpetusBridge` | core, impetus-3d |
| `joshua-engine` | `engine::KiranBridge`, `JoshuaSystem`, scene conversion | core, kiran |
| `joshua-scripts` | `script::ScriptRunner` | core, kavach-wasm |
| `joshua-ai` | `npc::ai` | core, hoosh-client |
| `joshua-guard` | `security` | core, t-ron, libro, sigil, patra, bote-core |
| `joshua-net` | `multiplayer::net` | core, majra |
| `joshua-audit` | `audit` | core, libro, sigil, patra |
| `joshua-video`, after v1 | `media` | core, tarang |

**Kept as they are:** every safety limit (64 KiB from a player, 64 MiB from the server, 32 strangers, 100 KiB for a script's call, 1,000 steps of
undo, 48,000 bytes of prompt), and that triangle meshes are refused: impetus still makes no contacts for them.

**Goes away:** `instinct_action`, which is deprecated; the splitting of a body's rotation into a shape and a turn about Z (D11).

---

## 5. Milestones

The numbers are lines of Rust code and unit tests. The 76 integration tests go with the milestone that completes what they use.

**Order:** M0 → M1 → M2 → M3 → M4. M5 to M9 need only M4 and can come in any order, but for M8, whose prompts tell how an NPC feels (M6).

**Each milestone ends with** the build and the tests on three targets, the truth gate, the digest of bits, `fmt`, `lint`, `vet`, the fuzzers, a twin for each
Rust benchmark, the ledger, the CHANGELOG, and a request to the maintainer to commit.

### M0 — Preparation

*Done when* every function has a source for its right values, and every gate has been seen to fail on a planted fault.

- [x] **0.1 Freeze** (2027-01-01). The maintainer tagged 0.2.0 (`21e9d77`). `cyrius port` moved the Rust code to `rust-old/`; the two scripts went there by hand, as in
      the sibling ports. Every file is the same as before.
- [x] **0.2 Scaffold** (2027-01-01). `cyrius.cyml`; the [gates](../../scripts/gates.sh) and CI for three targets, and a script that plants faults in them;
      `CLAUDE.md` for Cyrius; the decisions [0001](../adr/0001-port-to-cyrius.md) to [0004](../adr/0004-joshua-beside-kiran.md).
- [x] **0.3 Probes** (2027-01-01), answered in [`probes.md`](probes.md). Three things change: joshua checks the fields of its JSON itself, on bayan's tree, `contact.rs` doesn't port, and scripts can be limited in steps, which phase 8.1 decides.
- [x] **0.4 Oracle and ledger** (2027-01-01). The [oracle](../guides/oracle.md) has 29 references by two methods, MPFR and exact fractions. The [ledger](ledger.md) has the
      347 tests, 542 public items and 18 benchmarks that 1.0.0 ports, each with its phase, and the source of every number.
- [x] **0.5 Sweep for conflicts** (2027-01-01). The [register](conflicts.md) has C1 to C20. The maintainer decided the eleven rows that change what a game does, and the oracle knows their answers.

### M1 — Foundation (218 lines, 7 tests)

- [x] **1.1 Errors, IDs, random numbers, logging, settings** (2027-01-01). The first code of joshua, in `src/`, and the first bundle, `dist/joshua.cyr`, which a program in a
      project of its own uses on every target. `tests/answers.cyr` puts the port before the oracle from here on. *C3, C4, C6, C13*
- [x] **1.2 JSON** (2027-01-01): bayan reads and writes it, and joshua holds each field to being there, once, and of its kind ([0005](../adr/0005-bayan-reads-and-writes-json.md)). IDs and random
      numbers are saved and loaded. *C21 and C22 were found.*

### M2 — World (360 lines, 28 tests)

- [x] **2.1 The world** (2027-01-01): entities in the order of spawning, who is where with and without hisab's k-d tree, snapshots, and all of it as JSON. hisab and abaco joined (D16). *C5, C19, C20, C21, C23*

### M3 — Simulation and replay (779 lines, 47 tests)

*Done when* a simulation that is saved in the middle goes on as the original does, byte for byte, on three targets.

- [x] **3.1 The simulation** (2027-01-01): the tick loop, states, time, events, actions as data, metrics, and all of it as JSON. One that is saved in the middle goes on to the same bytes. Random
      numbers come from tyche (D15). *C8, C24, C25*
- [x] **3.2 Recordings** (2027-01-01): recorder, recordings and their player. The inputs of a recording, given to a new simulation, give the same recording again, to the last byte. *C26, C27, C28*

### M4 — NPCs and scenes (927 lines, 42 tests)

*Done when* the example in `lib.rs` runs: a scene is loaded, a guard walks to where they were sent, and the run is the same each time. From here on
joshua can be used without a window.

- [x] **4.1 NPCs** (2027-01-01): what they see, remember and decide, how they walk and hear, and the tick of all of them. After each tick an NPC is at the f64 nearest to the exact place, and one that is
      saved on the way goes on in the same bits. *C1, C12, C15, C16, C18, C29, C30, C31, D17*
- [x] **4.2 Scenes** (2027-01-01) in TOML, CYML and JSON ([guide](../guides/scenes.md)), templates, and `load_scene`, which loads all of a scene or nothing. *C32, C33, D17*
- [ ] **4.3 Scenes are written as TOML and CYML.** It waits for the pin: bayan 1.11.12 can write both (K12), and the cyrius after 6.8.8 is to have it. A release of bayan by its tag doesn't help, because abaco takes bayan
      from the toolchain, and that one wins. All suites pass with bayan 1.11.12 in the place of the pinned one. Nothing else waits for this.

### M5 — Editor (530 lines, 20 tests)

- [x] **5.1 The editor** (2027-01-01): commands that change a scene, a selection, a grid, and up to 1,000 steps to undo and do again, which takes no memory and leads back to the last byte. It can be saved with
      its history. *C13, C34, C35, D17*

### M6 — Feelings, creatures, navigation (648 lines and the bhava part of `npc`, 17 tests)

- [x] **6.1 Feelings** (2027-01-01): moods that fade and grow by the time of the simulation, relationships, and contagion, in the bundle `joshua-feelings` ([guide](../guides/feelings.md)). The core calls them by four functions that they register.
      A mood is the exact one, rounded once, after any number of ticks. *C11, C14, C36, C37, C38, D17*
- [x] **6.2 Creatures** (2027-01-01): animals that live by jantu's instincts, in the bundle `joshua-creatures` ([guide](../guides/creatures.md)). Drives go by the time of the simulation and are exact, and where a creature flees and wanders to is the
      nearest f64. Rivals are threats when `joshua-feelings` is there as well. *C7, C39, C40, C41, D17*
- [x] **6.3 Navigation** (2027-01-01): ways around what is closed, on raasta's grids, in the bundle `joshua-navigation` ([guide](../guides/navigation.md)). Cells are where the decimals say, and a path begins where the NPC stands and is exactly as long as it is.
      *C2, C42, C43, D17*

### M7 — Physics and kiran (1,284 lines, 41 tests)

*Done when* a ball that an NPC kicks rolls the same way on three targets, and kiran shows it where joshua has it.

- [ ] **7.1** Physics in 3D. *C9, C17*
- [ ] **7.2** The bridge to kiran 2, `JoshuaSystem`, scenes both ways. *C10*

### M8 — Scripts, models, guard (1,161 lines, 35 tests)

- [ ] **8.1** Scripts as WASM modules.
- [ ] **8.2** Scripts in Lua and others, when K1 is there. Does not hold up 8.3 and 8.4.
- [ ] **8.3** `AiDirector` and `discuss`, tested against a server of our own that answers as hoosh does.
- [ ] **8.4** `NpcGuard`.

### M9 — Network and audit (1,209 lines, 29 tests)

- [ ] **9.1** `GameServer` and `GameClient`.
- [ ] **9.2** `AuditTrail`: chain, signature, and the tick at which a recording was changed.

### M10 — Release 1.0.0

- [ ] **10.1** `tests/everything.rs` without its film: scripts, physics, replay and audit in one simulation, twice, with the same result, on three targets.
- [ ] **10.2** The v1.0 criteria of the roadmap, coverage of at least 80 %, benchmarks as Cyrius ÷ Rust, a guide for moving from the Rust crate.
- [ ] **10.3** Everything in §2.2 and §7 measured again on the cyrius of that day.
- [ ] **10.4** kiran is told that joshua no longer needs its `rust-old/`.

An audit by several reviewers follows as 1.0.1, as in the sibling ports. `rust-old/` goes when the ledger is closed, except for `media`, which stays until video
is ported.

---

## 6. Probes

Asked and answered in phase 0.3. The [report](probes.md) has the numbers and what they change.

| # | Question | Answer |
|---|---|---|
| P1 | Which bundles compile, alone and together, on three targets? | All of 1.0.0 in one program (§2.2) |
| P2 | Does kavach run Lua, a shell and wasmtime? | wasmtime, yes. Lua and a shell end with exit 126, "blocked command" (K1) |
| P3 | Do names that two libraries define do harm? | No. There are five |
| P4 | Does impetus-3d tell the point and normal of a contact that has just begun? Do its rays hit convex hulls? | Yes, but by no public call (K6). No |
| P5 | Does `#derive(Serialize)` read and write joshua's types? | It writes those without IDs and free JSON. Its readers take a broken text for a good one |
| P6 | Does bhava fade by the simulation's time alone? | Yes, in whole microseconds. Fading in every tick drifts (C11) |
| P7 | Can a script get its call on standard input, and be limited in steps? | Yes, and it stops at the same place on every machine |

---

## 7. Upstream ledger

| # | Where | What | Holds up |
|---|---|---|---|
| K1 | kavach | A way for a program to allow interpreters by name, such as `lua`. Today only a sandbox with a root file system of its own is free of the list. [Filed](https://github.com/MacCracken/kavach/blob/main/docs/development/issues/2027-01-01-joshua-scripts-in-lua-are-refused-by-name.md) | 8.2 |
| K2 | t-ron | 2.2.6 doesn't compile for Windows: `SIGHUP` is undefined. [Filed](https://github.com/MacCracken/t-ron/blob/main/docs/development/issues/2027-01-01-the-bundle-does-not-compile-for-windows.md) | the guard on Windows |
| K3 | agnosai, kavach | The full bundle of kavach, which agnosai needs, doesn't compile for Windows: `SYS_PRCTL` is undefined. [Filed](https://github.com/MacCracken/kavach/blob/main/docs/development/issues/2027-01-01-the-full-bundle-does-not-compile-for-windows.md) | nothing, as D4 went to hoosh's client |
| K4 | cyrius | 24 MiB of source for a program. Known, and to be repaired (D2) | nothing in joshua; a game with graphics, sound, network and models together |
| K5 | drishti, tarang | drishti 1.0.0, then the port of tarang | video, after v1 (D1) |
| K6 | impetus | A public call for the contacts of a step. [Filed](https://github.com/MacCracken/impetus/blob/main/docs/development/issues/2027-01-01-joshua-where-do-two-bodies-touch.md) | nothing: joshua reads the internal list, as kiran does |
| K7 | impetus | A hull lies 32 mm deep in the floor, and a box of the same size 10. [Filed](https://github.com/MacCracken/impetus/blob/main/docs/development/issues/2027-01-01-joshua-a-hull-lies-deeper-than-a-box.md) | nothing |
| K8 | ganita | **Repaired in 1.6.1** (2027-01-01), which comes with the cyrius after 6.8.8. Public names for its steps with two and three f64s. Filed: `2027-01-01-the-wide-steps-have-no-public-names.md`. **joshua calls none of them any more** (3.1): products are exact by the stdlib's public `f64_fma`, and normal numbers are tyche's. The request stays useful for kiran, and for NPCs that something pushes in every tick (4.1): each of them asks abaco anew, some 40 to 80 µs, which steps with pairs of f64s would do in one | nothing |
| K9 | bayan | **Repaired in 1.11.12** (2027-01-01), which comes with the cyrius after 6.8.8. The position of every value in the JSON tree, and not of numbers alone. Filed in bayan's `docs/development/issues/`, `2027-01-01-json-tree-keeps-a-position-for-numbers-only.md` | nothing: an error names the field, and no line |
| K10 | hisab | PCG32 with a stream, in memory of the caller's. Filed: `2027-01-01-pcg32-has-one-stream.md`. joshua doesn't need it any more (D15); the maintainer keeps the request for hisab to review | nothing |
| K11 | bhava | `apply_decay` loses what is below a microsecond at every call. **Repaired in 3.2.2** (2027-01-01), at the maintainer's word: `bhv_mood_vector_fade` says what is left of a mood after any time, rounded once. Filed: `2027-01-01-decay-loses-what-is-below-a-microsecond.md` | nothing: joshua uses it since 6.1 |
| K12 | bayan | Calls that write TOML and CYML. **Repaired in 1.11.12** (2027-01-01): `bayan_toml_v_build` and `bayan_cyml_doc_build`. It comes with the cyrius after 6.8.8 | **writing scenes, 4.3**: the pin has to move, which the maintainer says |
| K13 | cyrius | A strict form of the JSON readers that `#derive` generates. Filed: `2027-01-01-generated-json-readers-have-no-strict-form.md` | nothing: joshua checks the fields of its types on bayan's tree |
| K14 | tyche | A stream of the caller's own. **Repaired in 1.2.4** (2027-01-01), at the maintainer's word: `rng_stream_seed`, `rng_stream_u64`, `rng_stream_uniform` and `rng_stream_normal` on eight bytes of the caller's | nothing: joshua uses it since 3.1 |
| K15 | garjan | Another name for `rng_seed`, which is tyche's as well. **Repaired in 2.9.3** (2027-01-01): it is `rng_reseed` | games with kiran's sound, until kiran moves its garjan (K17) |
| K16 | cyrius | A call that gives a hash table back. Filed: `2027-01-01-a-hash-table-cant-be-given-back.md` | nothing: the table of a world lies in an arena |
| K17 | kiran | garjan 2.9.3, and the new name in one line of `src/sound_made.cyr`. Filed: `2027-01-01-garjan-2.9.3-renames-rng-seed.md` | a game with kiran's sound and joshua |
| K18 | cyrius | A hash table that can't grow refuses what it has held before. Filed: `2027-01-01-a-table-that-cant-grow-refuses-what-has-room.md` | nothing: a world empties its table and enters all again, by the public calls |
| K19 | ganita | Exact sums of f64s, as kiran asked for. **They are there since 1.6.2** (`ganita_sum64_add`), and come with a cyrius after 6.8.8 | nothing: joshua adds with pairs of f64s when moods spread, and asks abaco where these don't tell |
| K20 | bhava | `bhv_relationship_graph_get` looks at one relationship after the other, some 18 ns for each: 1 µs for an NPC that knows a hundred others. Filed: `2027-01-01-a-relationship-is-looked-up-from-the-front.md` | nothing. A hundred NPCs who all know each other take 2.6 ms for a tick, and as strangers 0.5 |

**K6 and K8 need a conversation with the maintainer**: in both joshua goes around a library, or plans to ([0005](../adr/0005-bayan-reads-and-writes-json.md)). Nothing more is built on them before that.

K1 to K3 and K6 to K17 were filed in their repositories' `docs/development/issues/` on 2027-01-01, after a look at the newest version of each. The maintainer says when they are repaired. K4 is planned in cyrius, and K5 is the order of work
there, so neither needs an issue.

---

## 8. Risks

| Risk | What is done about it |
|---|---|
| joshua and kiran 2 both have scripts, questions to models, drives and a network | D7 and its ADR, written in phase 0.2 |
| Two libraries define the same name, and the last one silently wins | None does harm today (P3). `port-fit.py --names` becomes a gate, as updates can change that |
| The lenient reader takes a broken recording for a good one | the strict reader in M1, with the Rust tests for broken files |
| Threads in the place of tokio: a thread that hangs holds up the end of the game | as in kiran: a thread for each question, which nobody waits for |
| kiran moves on while joshua is ported | the bridge comes late (M7), on the version that is released by then |

---

## 9. After 1.0.0

1. **Video** (D1): `joshua-video` on tarang, as soon as tarang is ported.
2. **The open items of the [roadmap](roadmap.md)** (D9): tick hooks, dialogue, personality traits, swarms, a fuller exchange of scenes with kiran.
3. A `joshua` command that checks a scene and runs it without a window. The Rust crate never had one, although its `CLAUDE.md` says "library crate + binary".
