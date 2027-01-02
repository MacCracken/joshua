# 0002 — What is different from Rust 0.2.0

**Status**: Accepted. The list grows: rows are added at the end, and never renumbered
**Date**: 2027-01-01

## Context

Everything ports ([0001](0001-port-to-cyrius.md)). But Cyrius is another language, the libraries below have gone on by at least one major version each, and some of what 0.2.0
does is wrong. Whoever moves from the Rust crate needs to know each place where joshua 1.0.0 is not the same, and why.

## Decision

**Each difference in what joshua offers is a row here, with its reason.** A difference in a number, and not in the offer, is a row in the
[register of conflicts](../development/conflicts.md). The guide for moving from Rust is written from both.

| # | Rust 0.2.0 | joshua 1.0.0 | Why | From |
|---|---|---|---|---|
| 1 | Feature flags | Bundles in `dist/`. The core needs none of the others | A program in Cyrius lists the bundles it uses. It has no features of a library to turn on | plan §4 |
| 2 | `Result<T, JoshuaError>` with 10 variants | A `Result` with a joshua error code, and a text that says what is wrong | The language has no error types that carry a text | plan §2.1 |
| 3 | `Npc` has fields for feelings only with the feature `npc` | Feelings, creatures and the guard register themselves with the core | The core can't have fields that depend on another bundle | plan §2.1 |
| 4 | Language models through agnosai | Through hoosh's client. `AiDirector` keeps its calls | joshua only ever asks one agent at a time. agnosai can go behind it later | D4 |
| 5 | Scripts in Lua, WASM and others | WASM first. Lua and others as soon as kavach lets a program allow them | kavach 3.14 refuses to start interpreters by name. It is [filed](https://github.com/MacCracken/kavach/blob/main/docs/development/issues/2027-01-01-joshua-scripts-in-lua-are-refused-by-name.md) | D5 |
| 6 | Feelings in f32 | In f64 | kiran has them in f64, and a program has one of the two | D10 |
| 7 | A body reports its turn about Z only, and may not spin about X or Y | Bodies turn freely | impetus can do it in 3D since 2.0.0 | D11 |
| 8 | Scenes in TOML | In TOML and CYML | As in kiran | D12 |
| 9 | Files of 0.1.0 are read as well | Files of the Rust versions are not promised to load | Nobody has any that we know of | D12 |
| 10 | Digests in an audit trail are BLAKE3 | SHA-256 | No library here has BLAKE3, and libro's own chain is SHA-256. Old trails can't be continued or checked | D12 |
| 11 | The network, scripts and models run on tokio | On threads | There is no tokio | D13 |
| 12 | `CreatureState::instinct_action` | Not there | Deprecated in 0.2.0. `act` does what it was meant to do | plan §4 |
| 13 | `media`: video | Not in 1.0.0. It comes after it | tarang isn't ported yet | D1 |
| 14 | A setting such as a cell of 0.1 is the nearest f64 | It is the decimal that is written | Otherwise whole places lie in the wrong cells, and whoever walks at 0.3 arrives a tick late | C1, C2, C9, C13 |
| 15 | Physics gets the length of its step from the game, usually `dt()` | One step for each tick, unless a game gives a length | A rounded 1/60 is none, and needed a tolerance | C9 |
| 16 | Feelings grow by the tick | By time, as fast as at 60 Hz | They faded by time already | C14 |
| 17 | Who hears somebody depends on the order of the NPCs | On where everybody was when the tick began | As for seeing | C15 |
| 18 | NPCs see entities of the kind `Trigger` | They don't | They are documented as invisible | C16 |
| 19 | `step_physics` works in a simulation that is paused or over | It returns an error | As `step` and `tick_npcs` do | C17 |
| 20 | Who can't get somewhere tries again after 1 to 60 ticks | After 60 | So it is documented | C18 |
| 21 | A random range can give its upper end, and a huge one gives infinity | Never the end, and a number | So it is documented, or the exact value | C3, C6 |
| 22 | `JOSHUA_LOG` takes a filter for each module, as `tracing` has them: `joshua::world=debug` | One level: `debug`, or `joshua=debug`. Anything else gives `warn`, and a warning | sakshi has one level for the whole process. raasta and bhava read their variables in the same way | phase 1.1 |
| 23 | `logging::try_init` does nothing if the program has a subscriber already | `joshua_log_init` sets sakshi's level the first time it is called. A program that sets the level itself doesn't call it | sakshi can't tell whether somebody has set it up | phase 1.1 |
| 24 | `EntityId::new` and `NpcId::new` end the program when the system has no random numbers | They return an error | No function of the library ends the program | phase 1.1 |
| 25 | An I/O error has the system's words: `No such file or directory (os error 2)` | What was being done, and the number: `… (errno 2)`. The number is in the record as well | The words differ between systems | phase 1.1 |
| 26 | What is wrong with a JSON text is a `serde_json::Error`, in its words, with a line and a column | A `JoshuaError`. What is no JSON has bayan's words, a line and a column. A field that is missing or of another kind has its name: `` `inc` is missing `` | bayan reads it. The place of a field comes with K9 | phase 1.2 |
| 27 | A number that is none, or infinite, is saved as `null`, and the file can't be loaded | Saving it is an error that says so | A game should hear of it while it still has the simulation | C21 |
| 28 | Entities, worlds and snapshots give their memory back by themselves | `joshua_entity_free`, `joshua_world_free`, `joshua_snapshot_free`. A world owns the entities in it | Cyrius has no destructors | phase 2.1 |
| 29 | A property is a `serde_json::Value` | It is set to a value of bayan's, and given back as its JSON text. The names in it are in the order of their bytes, as in 0.2.0 | bayan reads and writes the JSON ([0005](0005-bayan-reads-and-writes-json.md)) | phase 2.1 |
| 30 | Several threads can ask a `World` at once | One thread at a time, for all worlds together | hisab has one memory for its answers, and joshua one evaluator of abaco's | phase 2.1 |
| 31 | `query_radius` gives a `Vec` | A vec in memory that the caller names | A game can give back the answers of a tick all at once | phase 2.1 |
| 32 | A property can be nested as deep as memory allows, also where nobody can load it again | More than 120 levels are an error when it is set or loaded | C23: what is saved or sent can be loaded | phase 2.1 |
| 33 | `SimRng` is PCG32: a seed and a stream give certain draws, and it is saved as `state` and `inc` | `JoshuaRng` is a stream of tyche's: other draws for the same seed, 53 bits in a number from 0 to 1 and 52 in a range, and `state` alone. A file with an `inc` is refused | Random numbers come from tyche | D15 |
| 34 | `sim_time` is the number of ticks times a rounded `dt()` | The nearest f64 to the exact time, with the scale as the decimal that is written | 3 ticks at 20 Hz are 0.15 | C8 |
| 35 | `run_ticks(0)` and `run_to_completion` without a tick to run give an empty list in every state | An error, when the simulation was not started or is paused | So it is documented | C25 |
| 36 | A saved simulation that runs on after its last tick is loaded | It is refused | It would have a tick more than it may | C24 |
| 37 | `SimulationConfig::with_…` | The fields of `JoshuaSimulationConfig` are set. `max_ticks` is JOSHUA_NO_LIMIT, −1, for none | Cyrius has no chains of calls that give back a copy, and no `Option` in a field | phase 3.1 |
| 38 | A `TickResult`, an event and a simulation give their memory back by themselves. Spawning, emitting and despawning can't fail | `joshua_tick_result_free`, `joshua_tick_results_free`, `joshua_simulation_free` and so on. Whatever needs memory can fail, and has changed nothing then | Cyrius has no destructors, and no function of the library ends the program | phase 3.1 |
| 39 | Files of 0.1.0, without `rng`, `ids_issued` and `pending_events`, are loaded | Every field has to be there | Nobody has such files (D12), and a field that is missing is a mistake | phase 3.1 |
| 40 | `REPLAY_VERSION` is 1 | `JOSHUA_REPLAY_VERSION` is 2, and the only one that is read | The same seed gives other random numbers | C26 |
| 41 | A recording is taken with an input of another tick than its frame, and with a rate or a scale that no simulation can have. A saved player may stand anywhere | They are refused | They contradict themselves | C27, C28 |
| 42 | `ReplayRecorder::finish` takes the recorder, and a recording that can't be finished is lost with it | After an error the recorder still has everything. After success it is as new | A game that has forgotten its snapshot can still set it | phase 3.2 |
| 43 | `FrameRecord::new` and `ReplayRecorder::record` take lists of inputs and events | `joshua_frame_record_add_input` and `joshua_frame_record_add_event` add them one by one | So it is plain who owns a list | phase 3.2 |
| 44 | An NPC that walks is moved from the place where it was, by a rounded step | It is at the nearest f64 to the exact place, counted from where it set off. Whoever is moved by others, or gets another speed, sets off anew. A saved NPC has where that was, in `walk` | It arrives in the right tick, and doesn't drift | C1 |
| 45 | `tried` ways are looked for again when the age of the NPC is a multiple of 60 | 60 ticks after the last try, which a saved NPC has in `tried_at` | So it is documented | C18 |
| 46 | Triggers are seen. Who hears depends on who has moved already | Nobody sees a trigger. Everybody hears from where they were when the tick began | An invisible zone; the order of the list doesn't matter | C15, C16 |
| 47 | The last one who goes out of sight leaves no memory; a rule that holds on begins anew in every tick | "Saw: nothing"; once, until something else comes in between | The documentation says so | C29, C30, C31 |
| 48 | `NpcMemory::iter` and `recent` give iterators and lists, `perceive` the entities with their names | `joshua_npc_memory_entry` and `_recent` give one by its number. `joshua_npc_perceive` gives copies, which the caller gives back | Cyrius has no iterators and no destructors | phase 4.1 |
| 49 | The way around obstacles is found by a closure | By a function with a `ctx` of its own, which adds places with `joshua_route_add` | Cyrius functions have no surroundings of their own | phase 4.1 |
| 50 | `priority` and `speed` may be missing in JSON | Every field has to be there. Scenes, which people write, may leave them out (4.2) | A field that is missing in a saved file is a mistake | phase 4.1 |
| 51 | A word in a scene that there isn't is passed over | The scene is refused: `entities[1]: there is no such word: postion`. So is a scene as JSON, but for that the rules are the same as in TOML | A mistake in what people write by hand would go unseen | C32 |
| 52 | `inf` and `nan` in a scene are read, and found by `validate`; in `properties` they become `null` | Both are refused when the scene is read, but for a radius of `inf` | Neither can be saved (C21) | D17 |
| 53 | A date in `properties` becomes an object with a name that is private to the crate `toml` | Its text, as it is written | That is what a game can use | phase 4.2 |
| 54 | – | Refused in a scene in CYML: a text for an entry without an `npc`, a personality both as the text and in `personality_prompt`, and a text below the head without any entry | Each would say something that nobody hears | C33, D17 |
| 55 | `SceneEntity` and `EntityTemplate` have fields of their own for tags, properties, kind and place | Both have a `JoshuaEntity` in them, for which there are functions already | One way to tag and to set instead of three | phase 4.2 |
| 56 | `SceneDefinition::to_toml` | Not there yet: a scene is saved as JSON until the pin moves to a cyrius whose bayan writes TOML | joshua writes none of its own ([0005](0005-bayan-reads-and-writes-json.md)) | K12, phase 4.3 |
| 57 | Moving a selection on a grid snaps each entity by itself. Selecting counts as a change of the scene | The arrangement stays as it is. Only what changes the scene counts | They belong together; nobody wants to save what they have only looked at | C34, C35 |
| 58 | A step of the history has each entity as it was before and after, and a saved editor has `world` and `extras` | A step has the other state alone, and the two trade places. A saved editor has `entities`, and in each change `other` | Undoing takes no memory and can't fail, and a history takes half the room | phase 5.1 |
| 59 | A saved editor is loaded whatever its history says | Its history is gone through once. Refused are a change that doesn't fit who is there, one that its command doesn't make, a selection with somebody who isn't there or is in it twice, and lists of different lengths | The editor would break later, or undo something else than it says | D17 |
| 60 | `SceneEditor::run` takes the command, and one that fails is lost | After an error the command still belongs to the caller, and is as it was | It can be tried again | phase 5.1 |
| 61 | Groups of commands in groups are saved, however deep | An error, when nobody could load them again | As for properties | C23 |
| 62 | `Npc::emotional_state` and `relationships` are fields, made with the NPC | `joshua_npc_emotional_state` and `joshua_npc_relationships` give bhava's records, which are made when they are first needed. `joshua_npc_mood` copies the mood | The core can't have fields of another bundle's types | row 3, phase 6.1 |
| 63 | `with_emotional_baseline` begins anew: a half-life that was set before is 300 s again, and causes are gone | Only the mood and the baseline change | The order of two settings doesn't matter | phase 6.1 |
| 64 | `stimulate` and `record_interaction` with an infinity or a NaN leave the mood as it was, and the NPC remembers "(joy NaN)" | An error, and nothing is remembered | A mistake in the game would go unseen | phase 6.1 |
| 65 | `apply_mood_contagion(npcs, world)` works in any state of a simulation | `joshua_simulation_apply_mood_contagion` takes the simulation, for the length of its ticks, and is an error when that isn't running | As `tick_npcs` | C36, phase 6.1 |
| 66 | `allies` and `rivals` return lists | They put addresses into an array of the caller's, and return how many there are | As in bhava: a list would have to be given back | phase 6.1 |
| 67 | A saved NPC has `emotional_state` and `relationships`. In 0.1.0 and earlier `last_updated` was the time of the wall | It has `mood_time` as well: the tick of the mood, and what it was when something last changed it. `last_updated` is the simulation's time, to a microsecond | So the loaded NPC goes on in the same bits | C11, phase 6.1 |
| 68 | `CreatureState::act` works in any state of a simulation, and for any NPC | An error when the simulation isn't running, and for an NPC that doesn't listen | As `tick_npcs`; the game would think that it lives | C40, phase 6.2 |
| 69 | `CreatureState::tick` does nothing, without a word, when the NPC's entity isn't in the world | An error | As for `act` | phase 6.2 |
| 70 | `instincts` is a list, and `dominance`, `agility` and `relative_size` are f32 | `joshua_creature_instinct` gives one of up to nine. The three are f64, and rounded to f32 for jantu | There are nine kinds, so a creature takes no memory but its own. 0.7 is written as 0.7 | phase 6.2 |
| 71 | A saved creature may lack `agility`, `relative_size`, `goal` and `known` | Every field has to be there, and there are more: how each drive has come about, where it was heading and what it has missed | As for NPCs (row 50). So a loaded one goes on in the same bits | C7, C41 |
| 72 | A creature that wanders, and finds no way to a place, tries another one in every tick | It waits for 60 ticks | As an NPC does (C18). Each try is remembered, and a memory of 100 would be full after two seconds | phase 6.2 |
| 73 | The ID in `NpcAction::Interact` is parsed by the crate `uuid` | `joshua_entity_id_from_text` | Cyrius has no such type | phase 6.2 |
| 74 | `Navigator::new`, `Navigator::try_new` | `joshua_navigator_new`, which can fail | One that always gives something gives a grid on which nobody finds a way | C43, phase 6.3 |
| 75 | A path begins in the middle of the first cell, at the height of the grid | Where the NPC stands, at its height | It went back and down at first, and its length was wrong | C42, phase 6.3 |
| 76 | `world_to_grid` puts a place that is no number into cell 0 | An error | It is in no cell, as for raasta (its row 28) | phase 6.3 |
| 77 | `Navigator::next_move` and `Navigator::step_path` | `joshua_nav_path_next_move` and `joshua_nav_path_step`, which give an action, or 0 where there was `None`, and can fail | They use the path alone. An action takes memory | phase 6.3 |
| 78 | A `NavPath` of waypoints that are no numbers is made, and has no length | An error | It can't be walked, drawn or saved | phase 6.3 |
| 79 | A navigator with a cell of infinite cost is saved with a `null`, and can't be loaded | It can | raasta reads that `null` as infinity again (its row 24) | phase 6.3 |
| 80 | `grid` and `grid_mut` | `joshua_navigator_grid`. `GridPos` and `NavGrid` are `RaastaGridPos` and `RaastaNavGrid`, and not named again | There is no borrowing, and raasta's bundle is there anyway | phase 6.3 |

## Consequences

- **Positive** — Nobody has to find a difference by surprise.
- **Negative** — A row has to be written in the phase that makes the difference. The gates can't see that one is missing. The ledger of phase 0.4 sees it for functions and
  tests that don't port.

## Alternatives considered

- **One record for each difference.** Most are a sentence. One that needs more gets a record of its own, and its row names it.
- **Only the guide for moving from Rust.** That one is written at the end, and the reasons would be forgotten by then.
