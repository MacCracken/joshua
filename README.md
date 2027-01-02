# Joshua

**Joshua** (WarGames: "Shall we play a game?") — AI-native game manager and simulation runtime for the AGNOS ecosystem.

Joshua is NOT a game engine — that's [kiran](https://github.com/MacCracken/kiran). Joshua is the game manager on top of it: AI NPCs, headless simulation, deterministic replay and scenes.

## Status

**Being ported from Rust to Cyrius.** `main` has its foundation, the world, the tick loop, recordings, NPCs with feelings, creatures, ways around obstacles, scenes and the editor so far: [state.md](docs/development/state.md) says how far it is, and the [plan](docs/development/joshua-port-plan.md) what comes when. The port will be 1.0.0.

**To use joshua today, take the Rust crate 0.2.0** at the tag of that name. It is a pre-release, and the last version in Rust. This is what it has, and what 1.0.0 will have again, but for video, which comes after it:

| Module | Feature | What it does |
|---|---|---|
| `simulation`, `world`, `replay`, `scene` | — | Deterministic tick loop, entities, recordings, TOML scenes |
| `npc` | — | Perception, memory, scripted and rule-based actions, walking and talking |
| `npc`, `npc::ai` | `npc` | Emotions and relationships (bhava); decisions and conversations by language models (agnosai) |
| `creature` | `creature` | Instincts (jantu): creatures eat, drink, rest, explore, flee and fight |
| `navigation` | `navigation` | Grid pathfinding (raasta) |
| `engine` | `engine` | Entity sync and scene conversion for kiran 1.1 |
| `physics` | `physics` | Rigid bodies, collisions and raycasts (impetus) |
| `script` | `sandbox` | Lua, WASM and other scripts in a sandbox (kavach). Linux only; needs `lua` or `wasmtime` |
| `multiplayer` | `multiplayer` | Server and client over TCP (majra). Not encrypted |
| `audit` | `audit` | Signed, tamper-evident record of a run (libro) |
| `media` | `media` | Film a simulation, or watch a video (tarang). Needs a C++ compiler |
| `security` | `security` | Policy and prompt injection checks for AI-driven NPCs (t-ron) |
| `logging` | `logging` | `tracing` output, set up with `JOSHUA_LOG` |
| `editor` | — | Changes scenes, with undo and redo. The user interface is up to the application |

## Use 0.2.0

Joshua needs Rust 1.100 or later. It is not on crates.io:

```toml
[dependencies]
joshua = { git = "https://github.com/MacCracken/joshua", tag = "0.2.0" }
```

`cargo doc --open --all-features` shows the documentation. It starts with an example, and with what an application has to do for its runs to be reproducible.

## Work on the port

```sh
cyrius deps && cyrius build && cyrius test
bash scripts/gates.sh                      # every check, on every target that this machine can run
```

See [getting started](docs/guides/getting-started.md) and [CONTRIBUTING.md](CONTRIBUTING.md). Why things are as they are is in the [decision records](docs/adr/README.md).

## License

GPL-3.0-only
