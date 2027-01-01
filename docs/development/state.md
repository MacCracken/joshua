# joshua — Current State

> Refreshed with every phase. `CLAUDE.md` is preferences, process and procedures (durable); this file is **state** (volatile).

**Last updated**: 2027-01-01, after phase 0.2

## Version

**0.2.0** is the last release in Rust: tag `0.2.0`, commit `21e9d77`, 2027-01-01. Its code is frozen in `rust-old/` and can also be read with
`git show 0.2.0:src/…`. The port will be released as **1.0.0** ([plan](joshua-port-plan.md), D3). Until the maintainer changes `VERSION`, it says 0.2.0.

## The port

| Phase | State |
|---|---|
| **0.1 Freeze** | **done** 2027-01-01: the Rust code is in `rust-old/`, every file as it was |
| **0.2 Scaffold** | **done** 2027-01-01: manifest, gates, CI for three targets, `CLAUDE.md`, decisions 0001 to 0004 |
| **0.3 Probes** | next. P1, P2 and P3 are answered; P4 to P7 are open ([plan, §6](joshua-port-plan.md#6-probes)) |
| 0.4 Oracle and ledger, 0.5 Sweep for conflicts | not started |
| M1 to M10 | not started |

Nothing of joshua itself is ported yet. `src/main.cyr` prints one line.

## Checks after phase 0.2

On cyrius 6.7.24:

- `scripts/gates.sh` passes, but for two parts that have nothing to look at yet: benchmarks and fuzzers, which begin with M1.
- One suite, `tests/scaffold.tcyr`, with 8 checks: products and shifts of 64 bits, and five of the functions that joshua computes with. It prints the
  same on x86_64 Linux, with checked bounds, on aarch64 (qemu) and on Windows (wine).
- `scripts/gates_faults.py` plants 21 faults. Each is refused, by the part that is there for it.
- **The new CI has not run yet.** Its Windows part is kiran's recipe. What its jobs without qemu and wine do was tried here with both hidden.

## Waiting for others

K1 to K3 in the plan's [ledger](joshua-port-plan.md#7-upstream-ledger) are filed in kavach and t-ron. The maintainer says when they are repaired. None holds up M0 to M7.
