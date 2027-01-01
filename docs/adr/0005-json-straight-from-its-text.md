# 0005 — JSON is read straight from its text, and not by a tree

**Status**: Proposed. Built in phase 1.2; the maintainer has not decided on it yet
**Date**: 2027-01-01

## Context

joshua saves and sends 85 types as JSON. The readers that the compiler generates take a missing field for 0, so joshua has its own ([P5](../development/probes.md#p5--json)). The report of phase 0.3, and the plan after it, said that they
go "on bayan's tree": bayan reads a text into a tree, and joshua looks for the fields in it. kiran does it so for its messages.

Two things spoke against it when it was to be built:

- **Where something is wrong.** bayan says it for what is no JSON. For what is JSON, but not what joshua needs, its tree knows the place of numbers only. "`kind` has to be a text" would have none.
- **Memory.** Measured on 2027-01-01 with bayan of cyrius 6.7.24, on texts made for it. Each time is the best of several, one after the other on a machine that was busy, where joshua's reader only went past the values:

| Text | Size | The tree takes | Time | joshua's reader takes | Time |
|---|---:|---:|---:|---:|---:|
| a recording of 5,000 frames | 4.2 MB | 27.3 MB | 157 ms | nothing | 69 ms |
| a list of 400,000 empty lists | 1.2 MB | 40.4 MB | 96 ms | nothing | 29 ms |

A server may send 64 MiB (`MAX_FROM_SERVER` in 0.2.0). Of empty lists, that would be a tree of 2.2 GB.

## Decision

**A reader goes through the text once, from front to back, and puts each value where it belongs** (`src/json_read.cyr`). It names the fields that it knows, and which of them have to be there; they may come in any order. What is wrong is refused with its line
and column.

**JSON whose shape is a game's own stays a text**, in one form (`src/json_free.cyr`): no blanks, names in order, numbers as serde_json writes them. Two values are the same when their texts are. A copy is a copy of bytes, and writing it costs nothing.

**What is right is not for joshua to say.** `scripts/oracle/texts.py` holds the reader against Python's `json` on thousands of texts, right ones and spoilt ones, in every run of the gates.

## Consequences

- **Positive** — A text takes as much memory as what it says, and no more. Nobody can make a server or a player run out of it with a small message.
- **Positive** — Every error has its place.
- **Positive** — The core needs bayan for TOML and CYML only, from phase 4.2 on.
- **Negative** — Some 700 lines of joshua's own that bayan has as well: texts with their escapes, UTF-8, the grammar of numbers.
- **Negative** — A game that wants to look into a payload has to read its text. What it gets for this is decided with the first type that has one (2.1).

## Alternatives considered

- **bayan's tree**, as planned. See above.
- **bayan's events** (`bayan_json_stream_parse`), which build no tree. They don't say where they are, and a reader for each of 85 types would have to keep track of what it is in the middle of.
- **The generated readers, and then writing the value again and comparing**, as kiran does for components of a game. It refuses fields in another order, and says neither what is wrong nor where.
