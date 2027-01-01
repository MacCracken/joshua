# 0002 — What is different from Rust 0.2.0

**Status**: Accepted. The list grows: rows are added at the end, and never renumbered
**Date**: 2027-01-01

## Context

Everything ports ([0001](0001-port-to-cyrius.md)). But Cyrius is another language, the libraries below have gone on by at least one major version each, and some of what 0.2.0
does is wrong. Whoever moves from the Rust crate needs to know each place where joshua 1.0.0 is not the same, and why.

## Decision

**Each difference in what joshua offers is a row here, with its reason.** A difference in a number, and not in the offer, is a row in the register of conflicts, which phase
0.5 begins; until then they are in the plan's [§3.1](../development/joshua-port-plan.md#31-conflicts-known-so-far). The guide for moving from Rust is written from both.

| # | Rust 0.2.0 | joshua 1.0.0 | Why | From |
|---|---|---|---|---|
| 1 | Feature flags | Bundles in `dist/`. The core needs none of the others | A program in Cyrius lists the bundles it uses. It has no features of a library to turn on | plan §4 |
| 2 | `Result<T, JoshuaError>` with 10 variants | A `Result` with a joshua error code, and a text that says what is wrong | The language has no error types that carry a text | plan §2.1 |
| 3 | `Npc` has fields for feelings only with the feature `npc` | Feelings, creatures and the guard register themselves with the core | The core can't have fields that depend on another bundle | plan §2.1 |
| 4 | Language models through agnosai | Through hoosh's client. `AiDirector` keeps its calls | joshua only ever asks one agent at a time. agnosai can go behind it later | D4 |
| 5 | Scripts in Lua, WASM and others | WASM first. Lua and others as soon as kavach lets a program allow them | kavach 3.14 refuses to start interpreters by name. It is [filed](https://github.com/MacCracken/kavach/blob/main/docs/development/issues/2027-01-01-joshua-scripts-in-lua-are-refused-by-name.md) | D5 |
| 6 | Feelings in f32 | In f64 | kiran has them in f64, and a program has one of the two | D10 |
| 7 | A body reports its turn about Z only, and may not spin about X or Y | Bodies turn freely | impetus can do it in 3D since 2.0.0 | D11 |
| 8 | Scenes in TOML | In TOML and CYML | As in kiran | D12 |
| 9 | Files of 0.1.0 are read as well | Files of the Rust versions are not promised to load | Nobody has any that we know of | D12 |
| 10 | Digests in an audit trail are BLAKE3 | SHA-256 | No library here has BLAKE3, and libro's own chain is SHA-256. Old trails can't be continued or checked | D12 |
| 11 | The network, scripts and models run on tokio | On threads | There is no tokio | D13 |
| 12 | `CreatureState::instinct_action` | Not there | Deprecated in 0.2.0. `act` does what it was meant to do | plan §4 |
| 13 | `media`: video | Not in 1.0.0. It comes after it | tarang isn't ported yet | D1 |

## Consequences

- **Positive** — Nobody has to find a difference by surprise.
- **Negative** — A row has to be written in the phase that makes the difference. The gates can't see that one is missing. The ledger of phase 0.4 sees it for functions and
  tests that don't port.

## Alternatives considered

- **One record for each difference.** Most are a sentence. One that needs more gets a record of its own, and its row names it.
- **Only the guide for moving from Rust.** That one is written at the end, and the reasons would be forgotten by then.
