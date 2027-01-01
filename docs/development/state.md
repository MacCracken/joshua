# joshua — Current State

> Refreshed with every phase. `CLAUDE.md` is preferences, process and procedures (durable); this file is **state** (volatile).

**Last updated**: 2027-01-01, after phase 1.2: **the foundation (M1) is done**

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
| **0.5 Sweep for conflicts** | **done** 2027-01-01: C1 to C20 in the [register](conflicts.md). The maintainer has decided all that change what a game does |
| **1.1** Errors, IDs, random numbers, logging, settings | **done** 2027-01-01 |
| **1.2** JSON, on bayan | **done** 2027-01-01. Two questions are open: [C21 and C22](conflicts.md#e-open-found-in-phase-12-and-not-decided) |
| **2.1** The world | next |
| M3 to M10 | not started |

The [ledger](ledger.md) has 15 of 347 tests and 23 of 542 public items. What is there is in `dist/joshua.cyr`, which a program can include. Its head says 0.2.0, as `VERSION` does.

| File in `src/` | What it is |
|---|---|
| `text.cyr` | texts of a limited length, without memory of their own |
| `error.cyr` | `JoshuaError`: a code, and a text that says what is wrong |
| `setting.cyr` | the decimal that a setting stands for. Its first caller comes with the simulation (3.1) |
| `json.cyr` | joshua's types as JSON, on bayan: each field is there, once, and of its kind ([0005](../adr/0005-bayan-reads-and-writes-json.md)) |
| `rng.cyr` | `JoshuaRng`: PCG32, and what is made of its draws |
| `ids.cyr` | `JoshuaEntityId` and `JoshuaNpcId` |
| `log.cyr` | `JOSHUA_LOG`, only with `-D JOSHUA_LOGGING` |

## Checks after phase 1.2

On cyrius 6.7.24:

- `scripts/gates.sh` passes, and nothing is skipped.
- Seven suites with 240 checks. They print the same on x86_64 Linux, with checked bounds, on aarch64 (qemu) and on Windows (wine), and so do the answers to 247 calls of the oracle.
- The oracle has 31 references, and the port answers 8 of them: 8,500 calls in the gate, none wrong.
- A program in a project of its own uses `dist/joshua.cyr` on all three targets, and on x86_64 with logging.
- Four fuzzers: ranges and settings of any f64, texts of any pieces, what `JOSHUA_LOG` can say, and generators and IDs as JSON that is nearly right.
- `scripts/gates_faults.py` plants 45 faults in the gates, and `scripts/oracle/faults.py` 43 in the oracle. Each is noticed.
- CI passed on all three targets up to phase 1.1. Phases 0.5 and 1.1 are in one commit, `b234f4a`. `3ce8e41` has phase 1.2 with a JSON reader of joshua's own, which was taken out again.

## Speed

`cyrius bench tests/foundation.bcyr` on the maintainer's machine, x86_64, the average of three runs. 0.2.0 has no benchmarks for these.

| | ns | | ns |
|---|---:|---|---:|
| a draw | 6 | an ID of a seed | 17 |
| a number from 0 to 1 | 9 | a random ID | 570 |
| a number of a range | 48 | the text of an ID | 98 |
| a normal number | 169 | a setting of 0.1, of 1/60 | 170, 1,120 |
| an error with its text | 97 | one that nobody wants to read | 8 |

JSON, on bayan, measured while the machine was busy and all of the above took twice as long: a generator is saved in 2.5 µs and loaded in 3.5, and an ID is loaded in 2.5.

## Waiting for others

K1 to K3, K6 and K7 in the plan's [ledger](joshua-port-plan.md#7-upstream-ledger) are filed in kavach, t-ron and impetus. The maintainer says when they are repaired. None holds up M0 to M7. So are K8 in ganita, K9 and K12 in bayan, K10 in hisab, K11 in bhava and K13 in cyrius. K12 holds up saving scenes (4.2). **Random numbers will come from tyche** (D15): it waits for K14 in tyche and K15 in garjan, both filed. K6 and K8 need a conversation with them first.
