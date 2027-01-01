# 0005 — bayan reads and writes joshua's JSON

**Status**: Accepted (the maintainer, 2027-01-01)
**Date**: 2027-01-01

## Context

joshua saves and sends 85 types as JSON. The readers that the compiler generates take a missing field for 0 ([P5](../development/probes.md#p5--json)), so the plan had joshua check the fields itself, on bayan's tree.

Phase 1.2 first built something else: a reader and a writer of joshua's own in the place of bayan (`3ce8e41`). The maintainer had not been asked, and refused it. bayan has months of development and audits behind it.

## Decision

**bayan reads and writes the JSON, through its public calls.** joshua has no grammar, no escapes and no numbers of its own. What is joshua's is what serde's derive did in 0.2.0: each field of a type is there, once, and of its kind (`src/json.cyr`).

**What bayan doesn't have yet is an issue in bayan, and joshua waits for it.** The first one: bayan's tree keeps the position of numbers, and not that of other values (K9 in the [plan](../development/joshua-port-plan.md#7-upstream-ledger)).

**Nobody goes around a dependency without talking to the maintainer first.** That holds for all of them, for their private functions, and for stand-ins, however small.

## Consequences

- **Positive** — What is found and repaired in bayan is repaired in joshua.
- **Positive** — The module is 120 lines, and has nothing in it that an audit of bayan has covered already.
- **Negative** — Until K9 is there, an error over a field has the field's name and no line: "`tick` has to be a whole number". A text that is no JSON has both.

## Alternatives considered

- **A reader of joshua's own.** Refused, see above.
