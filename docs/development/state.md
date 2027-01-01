# joshua — Current State

> Refreshed with every phase. `CLAUDE.md` is preferences, process and procedures (durable); this file is **state** (volatile).

**Last updated**: 2027-01-01, after phase 0.4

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
| **0.5 Sweep for conflicts** | next. It ends with questions for the maintainer |
| M1 to M10 | not started |

Nothing of joshua itself is ported yet. `src/main.cyr` prints one line.

## Checks after phase 0.4

On cyrius 6.7.24:

- `scripts/gates.sh` passes, but for two parts that have nothing to look at yet: benchmarks and fuzzers, which begin with M1.
- One suite, `tests/scaffold.tcyr`, with 8 checks: products and shifts of 64 bits, and five of the functions that joshua computes with. It prints the
  same on x86_64 Linux, with checked bounds, on aarch64 (qemu) and on Windows (wine).
- `scripts/gates_faults.py` plants 35 faults in these checks. Each is refused, by the part that is there for it.
- CI passed on all three targets with phase 0.2.
- The oracle's two methods agree on 8,792 calls, random ones and edges. 35 faults are planted in it, at least one for each reference, and each is noticed.
- The judge for the port's own answers lets exact ones pass, and none that is a step off. It has nothing to judge yet.
- The four probes in `scripts/probes/` print the same on x86_64 Linux, aarch64 (qemu) and Windows (wine). CI doesn't run them: they need the
  repositories of the libraries beside this one.

## Waiting for others

K1 to K3, K6 and K7 in the plan's [ledger](joshua-port-plan.md#7-upstream-ledger) are filed in kavach, t-ron and impetus. The maintainer says when they are repaired. None holds up M0 to M7.
