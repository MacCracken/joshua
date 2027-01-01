# Getting started with joshua

`main` is being ported from Rust to Cyrius and has nothing to use yet: [state.md](../development/state.md) says how far it is. For a joshua that works,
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
- `tests/` — suites (`.tcyr`), benchmarks (`.bcyr`) and fuzzers (`.fcyr`)
- `scripts/` — the gates, and what plants faults to test them
- `lib/` — the vendored stdlib. Filled by `cyrius deps`, never edited
- `rust-old/` — the Rust crate 0.2.0, to read what has to be ported
- `docs/` — the [plan](../development/joshua-port-plan.md), the [decisions](../adr/README.md), and this
