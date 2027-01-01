# 0001 — Port to Cyrius as 1.0.0: Rust 0.2.0 says what, accuracy says how much

**Status**: Accepted
**Date**: 2027-01-01 (the maintainer took the plan's decisions D3 to D14: "Accept all". The port began the same day)

## Context

AGNOS libraries are moving from Rust to Cyrius. joshua 0.2.0, released on 2027-01-01, is its last Rust release. Every library that it builds on is in
Cyrius already, but for tarang, which only its video needs. kiran, the engine it sits on, was ported in the days before and keeps its own Rust code until joshua has
moved.

## Decision

**joshua 1.0.0 is written in Cyrius.** The plan of record is the [port plan](../development/joshua-port-plan.md).

- **Rust 0.2.0 says which features there are.** It lies frozen in `rust-old/` and is read as text: functions, types, defaults, limits, the order of checks, tests. It is
  never edited, built or run.
- **Accuracy says what the right values are** ([0003](0003-one-error-limit.md)). A golden value is never what Rust printed.
- **Everything ports.** What doesn't has a written reason in [0002](0002-differences-from-rust.md).
- **A change of behaviour is shown to the maintainer** with both values before it is built.
- **Three targets at every milestone, with the same bits**: x86_64 Linux, x86_64 Windows and aarch64 Linux.
- **Video comes after 1.0.0** (D1). tarang is ported once drishti has reached its v1, and nothing else waits for it.
- **A limit of the compiler is not a limit of joshua** (D2). What cyrius 6.7.24 can't do yet is written down with that version and looked at again when the pin moves. It
  neither removes a feature nor decides how joshua is cut into bundles.
- **Open items of the roadmap come after the port** (D9), so that they are written once.

The names are `joshua_*`, `Joshua*`, `JOSHUA_*`, and `_joshua_*` for what is private (D14).

## Consequences

- **Positive** — The same seed gives the same run on every target. Rust took its sines and logarithms from the platform, and could promise that for one only.
- **Positive** — joshua proves itself with Cyrius, Python and MPFR. No Rust toolchain is pinned.
- **Negative** — `main` has no working joshua until the first milestones are done. Until then there is the tag `0.2.0`.
- **Negative** — Some results differ from those of 0.2.0. Each difference is listed with both values.
- **Neutral** — The Rust crate gets no new features, and no repairs.

## Alternatives considered

- **Rust's output as the reference.** It would define right as what Rust printed. Ten places are known already where that is wrong or differs from run to run.
- **Waiting for tarang.** It would hold up everything for one feature.
- **The roadmap's features first, in Rust.** They would be written twice.
