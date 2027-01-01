# joshua — Current State

> Refreshed with every phase. `CLAUDE.md` is preferences, process and procedures (durable); this file is **state** (volatile).

**Last updated**: 2027-01-01, after phase 0.1

## Version

**0.2.0** is the last release in Rust: tag `0.2.0`, commit `21e9d77`, 2027-01-01. Its code is frozen in `rust-old/` and can also be read with
`git show 0.2.0:src/…`. The port will be released as **1.0.0** ([plan](joshua-port-plan.md), D3). Until the maintainer changes `VERSION`, it says 0.2.0.

## The port

| Milestone | State |
|---|---|
| **M0 Preparation** | **0.1 done** 2027-01-01: the Rust code is in `rust-old/`, and a starter project for Cyrius in its place. Next: **0.2**, the scaffold |
| M1 to M10 | not started |

What `src/` holds today is the starter program of `cyrius port`. It prints one line. Nothing of joshua is ported yet.

## Checks of phase 0.1

- All 52 files that were moved have the same checksum as before. The 2 scripts and every tracked file are the same as in the tag.
- The starter project builds on cyrius 6.7.24 and runs on x86_64 Linux, aarch64 (qemu) and Windows (wine). `cyrius test`, `bench`, `fuzz`, `fmt --check`, `lint` and `vet`
  are clean.
- The new CI workflow is the one that `cyrius port` writes: one job on x86_64. It has not run yet.

## Not up to date yet

These still describe the Rust project. They are part of phase 0.2:

- `CLAUDE.md`: its checks are those of cargo, and it names two scripts that are in `rust-old/scripts/` now
- `README.md`: its table of modules and features is that of 0.2.0
- `docs/guides/getting-started.md`, and the first pages of `docs/adr/` and `docs/architecture/`: as `cyrius port` wrote them

## Waiting for others

K1 to K3 in the plan's [ledger](joshua-port-plan.md#7-upstream-ledger) are filed in kavach and t-ron. The maintainer says when they are repaired. None holds up M0 to M7.
