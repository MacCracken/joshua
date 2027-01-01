# joshua — Current State

> Refreshed with every phase. `CLAUDE.md` is preferences, process and procedures (durable); this file is **state** (volatile).

**Last updated**: 2027-01-01, after phase 2.1: **the world (M2) is done**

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
| **1.2** JSON, on bayan | **done** 2027-01-01 |
| **2.1** The world | **done** 2027-01-01 |
| **3.1** The tick loop | next |
| The rest of M3, and M4 to M10 | not started |

The [ledger](ledger.md) has 46 of 347 tests, 57 of 542 public items and 8 of 18 benchmarks. What is there is in `dist/joshua.cyr`, which a program can include. Its head says 0.2.0, as `VERSION` does.

| File in `src/` | What it is |
|---|---|
| `text.cyr` | texts of a limited length, without memory of their own |
| `error.cyr` | `JoshuaError`: a code, and a text that says what is wrong |
| `setting.cyr` | the decimal that a setting stands for. Its first caller comes with the simulation (3.1) |
| `json.cyr` | joshua's types as JSON, on bayan: each field is there, once, and of its kind ([0005](../adr/0005-bayan-reads-and-writes-json.md)) |
| `rng.cyr` | `JoshuaRng`: PCG32, and what is made of its draws |
| `ids.cyr` | `JoshuaEntityId` and `JoshuaNpcId` |
| `log.cyr` | `JOSHUA_LOG`, and what joshua tells, only with `-D JOSHUA_LOGGING` |
| `reach.cyr` | who is within a radius, exactly: hisab's distance, and abaco at the edge |
| `entity.cyr` | `JoshuaEntity`: its kind, place, tags and properties, and its JSON |
| `world.cyr` | `JoshuaWorld` and `JoshuaSnapshot`: the order of spawning, searches, JSON |

## Checks after phase 2.1

On cyrius 6.7.24, with hisab 3.6.2 and abaco 2.11.0:

- `scripts/gates.sh` passes, and nothing is skipped.
- Ten suites with 402 checks. They print the same on x86_64 Linux, with checked bounds, on aarch64 (qemu) and on Windows (wine), and so do the answers to the oracle.
- The oracle has 31 references, and the port answers 10 of them: 8,500 calls in the gate, none wrong. By hand 40,000 questions of who is within a radius, none wrong. About
  12,000 of them are at the very edge or close to it, some at sizes down to 10⁻³⁰⁰ and up to 10²⁹⁰. Without abaco
  291 of 3,000 such answers would be wrong.
- A world is played against the simplest one there can be: 20,000 random moves in the gate, 60,000 by hand. Both stay the same, and all memory is given back, also when there is not enough of it.
- An entity with 40,000 properties is loaded in 0.12 s. Before the review it took 37 s when their names came in falling order.
- A program in a project of its own uses `dist/joshua.cyr` with hisab and abaco on all three targets, and on x86_64 with logging.
- `scripts/gates_faults.py` plants 48 faults in the gates, and `scripts/oracle/faults.py` 43 in the oracle. Each is noticed.
- CI passed on all three targets up to `b7a5bfc`, which has all of phase 1.2. Phase 2.1 is not committed yet.

Programs are built with their dead code until the pin reaches cyrius 6.8.1: 6.7.24 refuses to take it out of one with abaco (`[build] dce`).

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

The world against Rust 0.2.0, whose numbers are the last ones in `rust-old/bench-history.csv`, from the same machine. joshua's are the best of three runs while it was very busy (a load of 27 on 16 cores), so they are more on the high side:

| Benchmark | joshua | Rust | |
|---|---:|---:|---:|
| `world_spawn_100` | 221 µs | 31 µs | × 7.1 |
| `world_despawn_1000` | 636 µs | 139 µs | × 4.6 |
| `world_query_radius_1000` | 22 µs | 4.4 µs | × 4.9 |
| `world_query_radius_10000` | 169 µs | 38 µs | × 4.4 |
| `world_query_radius_indexed_1000` | 48 µs | 7.8 µs | × 6.2 |
| `world_query_radius_indexed_10000` | 39 µs | 6.5 µs | × 6.0 |
| `world_rebuild_index_10000` | 7.1 ms | 3.2 ms | × 2.2 |
| `world_snapshot_500` | 297 µs | 55 µs | × 5.4 |

## Waiting for others

K1 to K3, K6 and K7 in the plan's [ledger](joshua-port-plan.md#7-upstream-ledger) are filed in kavach, t-ron and impetus. The maintainer says when they are repaired. None holds up M0 to M7. So are K8 in ganita, K9 and K12 in bayan, K10 in hisab, K11 in bhava and K13 and K16 in cyrius. K12 holds up saving scenes (4.2). **Random numbers will come from tyche** (D15): it waits for K14 in tyche and K15 in garjan, both filed. K6 and K8 need a conversation with them first.
