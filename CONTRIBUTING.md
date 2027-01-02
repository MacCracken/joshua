# Contributing to Joshua

Joshua is being ported from Rust to Cyrius ([port plan](docs/development/joshua-port-plan.md)). The Rust crate 0.2.0 is frozen in `rust-old/`: it says
which features there have to be, and is never edited.

## Setup

```sh
git clone https://github.com/MacCracken/joshua
cd joshua
cyrius deps --features feelings,creatures,navigation
cyrius build
cyrius test
```

You need the Cyrius toolchain at the version pinned in `cyrius.cyml`. The runs for the other targets need `qemu-aarch64` and `wine`, and the gates
need Python 3, with the library MPFR for the [oracle](docs/guides/oracle.md). No Rust.

## Process

The process, the rules for the port and those for Cyrius are in [CLAUDE.md](CLAUDE.md). In short: one phase at a time, the source of a right value
before the function, and everything clean before the next phase:

```sh
bash scripts/gates.sh                      # everything; CI runs the same script
bash scripts/gates.sh hygiene elf          # some parts; the script lists them
python3 scripts/gates_faults.py            # if you touched the gates: plants faults and sees whether they are caught
```

A part whose tool is missing is skipped by name.

## Tests

- An expected value comes from exact mathematics, a cited source or the oracle, never from what the code or the Rust crate printed
- A test that ports one of Rust's names it in a comment, `# rust src/world.rs: world_despawn`, and so does a function in `src/` that ports a public
  item. `scripts/ledger.py --open 2.1` lists what a phase still has to port, and `scripts/ledger.py` writes the [ledger](docs/development/ledger.md)
- A repair needs a test that fails without it
- A fuzzer ends with `assert_summary()` or `poison_sweep()`: without one a write past its last block goes unseen

## Pull requests

1. Fork, and branch from `main`
2. One logical change for each commit
3. Tests, and a CHANGELOG entry if behaviour changes
4. The cleanliness check passes

By contributing, you agree that your contributions are licensed under GPL-3.0-only.
