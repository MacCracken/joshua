# 0004 — joshua decides and remembers, kiran shows

**Status**: Accepted (D7: joshua keeps a world of its own, and its own scripts, models, drives and network). The rules for a program with both are new here
**Date**: 2027-01-01

## Context

joshua was written on top of kiran 1.1, which had entities, scenes and systems, and little that acts by itself. kiran 2 has more of that, and some of it sounds like joshua:

| | kiran 2 | joshua |
|---|---|---|
| Language models | A figure is asked a question, and the answer is a text. Nothing is done because of it ([024](https://github.com/MacCracken/kiran/blob/main/docs/adr/024-figures-that-are-asked.md)) | A model chooses what an NPC *does*. It is told what the NPC sees, feels and remembers, and the decision can be recorded and replayed |
| Drives | An animal wants something, and an event says so. Nobody is moved ([026](https://github.com/MacCracken/kiran/blob/main/docs/adr/026-feelings-and-drives.md)) | A creature goes to the food, eats, flees |
| Scripts | Belong to an entity, and have six commands for it, such as `move` and `play` ([023](https://github.com/MacCracken/kiran/blob/main/docs/adr/023-scripts-that-answer.md)) | Are called by the game or for an NPC, and answer with an action |
| Walking | People walk along ways and step aside for each other ([015](https://github.com/MacCracken/kiran/blob/main/docs/adr/015-people-who-walk.md)) | An NPC walks as part of an action, and a script waits until it has arrived |
| Network | Keeps the places of one world in step on several machines, over UDP ([022](https://github.com/MacCracken/kiran/blob/main/docs/adr/022-several-machines.md)) | A session: who is in it, passwords, chat, inputs, snapshots, over TCP |

The difference is the same in every row. kiran's side serves a game that is being shown, now. joshua's serves a *run*: it can go without a window, faster than time, and can be
recorded, replayed and checked.

## Decision

**joshua keeps a world of its own, and runs without kiran.** Only the bundle `joshua-engine` knows both.

**What belongs where**

- joshua: who decides what, memory, runs, recordings, audit, scenes as they are before a run, sessions.
- kiran: what is seen and heard, input, windows, the systems of a game that is being shown.
- Neither: what both need. That goes into the library below them, as ways to walk are in raasta and drives in jantu. Nobody copies from the other.

**In a program with both**

1. **For an entity of joshua's, joshua's world counts.** kiran is given its place, name and tags. What kiran moves comes back at a fixed point of the tick, as in 0.2.0.
2. **One decides.** An entity that joshua moves gets no walker, creature or moving script of kiran's. Two that move one entity would take turns, and a recording would hold only
   one of them.
3. **What kiran's side answers counts as an input**, like a key that is pressed: whoever wants to replay the run records it.

## Consequences

- **Positive** — Tests, training and servers need no engine, no graphics card and no sound.
- **Positive** — A run stays reproducible in a program that shows it.
- **Negative** — Some things exist twice and look alike. Whoever chooses between them needs this record, and the guide gets a page on it.
- **Negative** — Two worlds have to be kept in step, which costs time in every tick.
- **Neutral** — Rule 2 is a rule for the game. Whether `joshua-engine` can notice that it is broken is looked at in phase 7.2.

## Alternatives considered

- **Build on kiran's world.** Every simulation would need the engine, and its numbers are f32 where joshua's are f64.
- **Give up what kiran has as well.** kiran's versions don't act, don't remember and can't be replayed.
- **Put joshua's into kiran.** Then, too, every simulation would need the engine.
