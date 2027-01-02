# Getting started with joshua

`main` is being ported from Rust to Cyrius, and has its foundation, the world, the tick loop, recordings, NPCs, scenes and the editor so far: [state.md](../development/state.md) says how far it is. For a joshua that works,
take the Rust crate at the tag `0.2.0`, as the [README](../../README.md) shows.

## Build and test

```sh
cyrius deps                      # vendors the pinned stdlib into lib/
cyrius build                     # build/joshua
cyrius test                      # tests/*.tcyr
bash scripts/gates.sh            # every check, on every target that this machine can run
```

## Where things are

- `src/` — the library. `main.cyr` is a small program that says where the port stands
- `dist/` — the library in one file, which is what a game includes. `cyrius distlib --all` writes it from `src/`, and the gates fail if it is not current
- `tests/` — suites (`.tcyr`), benchmarks (`.bcyr`) and fuzzers (`.fcyr`). `answers.cyr` puts the library before the [oracle](oracle.md), and `consumer.cyr` uses it as a game does
- `scripts/` — the gates, what plants faults to test them, the oracle and the ledger
- `lib/` — the vendored stdlib. Filled by `cyrius deps`, never edited
- `rust-old/` — the Rust crate 0.2.0, to read what has to be ported
- `docs/` — the [plan](../development/joshua-port-plan.md), the [decisions](../adr/README.md), and this

## Use what is there

A program lists hisab, abaco, tyche and the modules that `dist/joshua.deps` names in its `cyrius.cyml`, and includes the four bundles.
[`src/simulation.cyr`](../../src/simulation.cyr), [`src/world.cyr`](../../src/world.cyr), [`src/npc.cyr`](../../src/npc.cyr), [`src/scene.cyr`](../../src/scene.cyr), [`src/scene_editor.cyr`](../../src/scene_editor.cyr) and [`src/replay.cyr`](../../src/replay.cyr) begin with how they are used,
[writing scenes](scenes.md) has all that a scene can say, and [tests/consumer.cyr](../../tests/consumer.cyr) is a whole program. For logging it is
compiled with `-D JOSHUA_LOGGING`, lists `sakshi` and `io` as well, and calls `joshua_log_init()`. Then `JOSHUA_LOG=debug` says how much is told.
