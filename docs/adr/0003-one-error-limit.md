# 0003 — One error limit for every function

**Status**: Accepted (D6)
**Date**: 2027-01-01

## Context

"Same seed and same inputs, same outputs" is what joshua is for. It says nothing yet about whether the outputs are right. In 0.2.0 an NPC that walks half a unit at 3 units
a second arrives after 11 ticks, where 10 are exact. A random number "below the upper end" can be the upper end. None of these is a wrong formula. Each is rounding that
nobody limited.

kiran, which shows what joshua simulates, has had [one limit for every function](https://github.com/MacCracken/kiran/blob/main/docs/adr/006-one-error-limit.md) since its
port. Both run in one program.

## Decision

**Every number that a joshua function computes is within 1 ulp of the exact result, in the format it is stored in. The limit is the same for all of them, and it is never
raised.** It is kiran's.

- *The exact result* is the documented formula in real arithmetic, for exactly the inputs given. A constant is the decimal that its source prints.
- **A setting is the decimal that is written**: the size of a cell, the spacing of a grid, a speed, a radius, a half-life, the scale of time, the length of a step. It is the shortest decimal that names its f64, so 0.1 is
  1/10. Places and whatever else a run works out are the numbers that they are. (The maintainer, 2027-01-01. kiran takes the f64 there, and has calls with whole numbers beside it.)
- *1 ulp* is the distance between the two neighbouring numbers of that format around the exact result.
- **State counts, too.** The time, a position on the way or a drive is within the limit after any number of ticks, not only after one.
- **A decision is the one that the exact value gives**: whether an NPC has arrived, whether somebody is in sight, in which cell a place is, how many steps of physics are due.
- **Whole numbers are exact**, and so are random draws and what is made of one of them. A normal number is the one that tyche defines, operation for operation (D15): what counts there is how they are spread, and that every target has the same bits.
- A function that can't meet the limit is not shipped.

**What the limit doesn't cover**: how good a model is, and the steps of impetus. joshua's own part of a step is exact: which bodies, which forces, in which order, and what is
copied back. The gate for the step itself is the same bits on every target.

**Who wins**: a cited source or exact mathematics against Rust's number; Rust's documentation against its code, if it is mathematically right.

**Who decides**: where only digits change, this record does. Where behaviour changes, the maintainer does, with both values before them. Every row is in the
[register](../development/conflicts.md). Those that phase 0.5 found were decided on 2027-01-01.

## Consequences

- **Positive** — The claim is checked and not argued: the port's own output against an oracle that shares no code with it.
- **Positive** — A run doesn't depend on how long it has been running.
- **Negative** — Sums that go on for a whole run have to be kept exactly, which costs time and memory. What it costs is measured.
- **Negative** — A setting has to be turned into a fraction, and a number beside an edge compared with whole numbers.
- **Negative** — An NPC of 0.2.0 that is replayed from its inputs may stand elsewhere than it did.

## Alternatives considered

- **Reproduce Rust's defects and file them for later**, as the house method for ports has it. kiran's rule is newer, and two rules in one program would leave nobody knowing
  which holds.
- **Rust's digits as they are.** They differ between platforms already.
