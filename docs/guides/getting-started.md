# Getting started with joshua

`main` is being ported from Rust to Cyrius, and has its foundation, the world, the tick loop, recordings, NPCs with feelings, creatures, ways around obstacles, scenes and the editor so far: [state.md](../development/state.md) says how far it is. For a joshua that works,
take the Rust crate at the tag `0.2.0`, as the [README](../../README.md) shows.

## Build and test

```sh
cyrius deps --features feelings,creatures,navigation   # fills lib/ with the pinned stdlib and the libraries of every bundle
cyrius build                     # build/joshua
cyrius test                      # tests/*.tcyr
bash scripts/gates.sh            # every check, on every target that this machine can run
```

## Where things are

- `src/` — the library. `main.cyr` is a small program that says where the port stands
- `dist/` — the library as a game includes it: `joshua.cyr`, and a bundle for each part that needs another library, so far `joshua-feelings.cyr`, `joshua-creatures.cyr` and `joshua-navigation.cyr`. `cyrius distlib --all` writes them from `src/`. It says that those don't compile, for it tries that without the core; the gates compile them as a game does, and fail if one is not current
- `tests/` — suites (`.tcyr`), benchmarks (`.bcyr`) and fuzzers (`.fcyr`). `answers.cyr` puts the library before the [oracle](oracle.md), and `consumer.cyr`, `consumer_feelings.cyr`, `consumer_creatures.cyr` and `consumer_navigation.cyr` use it as a game does. A folder in it has the suites of a bundle, or those with logging
- `scripts/` — the gates, what plants faults to test them, the oracle and the ledger
- `lib/` — the vendored stdlib. Filled by `cyrius deps`, never edited
- `rust-old/` — the Rust crate 0.2.0, to read what has to be ported
- `docs/` — the [plan](../development/joshua-port-plan.md), the [decisions](../adr/README.md), and this

## Use what is there

A program lists hisab, abaco, tyche and the modules that `dist/joshua.deps` names in its `cyrius.cyml`, and includes the four bundles.
[`src/simulation.cyr`](../../src/simulation.cyr), [`src/world.cyr`](../../src/world.cyr), [`src/npc.cyr`](../../src/npc.cyr), [`src/scene.cyr`](../../src/scene.cyr), [`src/scene_editor.cyr`](../../src/scene_editor.cyr) and [`src/replay.cyr`](../../src/replay.cyr) begin with how they are used,
[writing scenes](scenes.md) has all that a scene can say, [what NPCs feel](feelings.md) all about moods, [creatures](creatures.md) about animals, [ways around obstacles](navigation.md) about maps, and [tests/consumer.cyr](../../tests/consumer.cyr) is a whole program. For logging it is
compiled with `-D JOSHUA_LOGGING`, lists `sakshi` and `io` as well, and calls `joshua_log_init()`. Then `JOSHUA_LOG=debug` says how much is told.
