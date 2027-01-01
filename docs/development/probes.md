# The probes of phase 0.3

> Questions that had to be answered before the port writes its first module ([plan](joshua-port-plan.md#6-probes)). Asked and answered on 2027-01-01, on cyrius 6.7.24, with the versions of the libraries that
> `scripts/port-fit.py` names. The programs are in `scripts/probes/`, and `run.py` there runs one on all three targets and compares what it prints.
>
> **What is a limit here is one of these versions** and not of joshua. When the pin of cyrius moves, the probes are run again.

| Probe | Answer |
|---|---|
| **P1** Which bundles compile, alone and together? | All of 1.0.0 in one program, with 18.8 MB of source where 25.2 fit |
| **P2** Does kavach run Lua, a shell and wasmtime? | wasmtime, yes. Lua and a shell, no |
| **P3** Do names that two libraries define do harm? | No |
| **P4** Does impetus say where two bodies begin to touch? Do its rays hit hulls? | Where and in which direction: yes, but by no public call. Rays go through hulls |
| **P5** Can the JSON that the compiler generates hold joshua's types? | It writes some of them. It reads none of them safely |
| **P6** Do bhava's feelings fade by the simulation's time alone? | Yes, if joshua calls the right four functions |
| **P7** Can a script get its call on standard input, and be limited in steps? | Yes, both, and it stops at the same place on every target |

## What changes in the plan

1. **joshua writes its own reader and writer for JSON** (P5). That is more work in M1 than was planned, and a little in each milestone after it.
2. **`contact.rs` doesn't port** (P4): 126 lines that look for what impetus knows already.
3. **Scripts can get their call on standard input and a budget of steps** (P7), in the place of the environment variable `JOSHUA_EVENT` and of milliseconds. That changes what whoever writes a script sees, so it is *proposed*: the
   maintainer decides it with the questions of phase 8.1. kiran does both already.
4. **A new conflict, C11** (P6): a mood that fades in every tick drifts from the exact value.

## P1 — Sizes

`scripts/port-fit.py --all`: everything that 1.0.0 uses compiles in one program on x86_64 and aarch64, and on Windows without the guard (K2). `scripts/port-fit.py --targets` has each part alone. No
library calls a function that is missing on a target, but for `kavach-confine` on Windows (`sys_getuid`), which joshua doesn't use there.

Three libraries have newer versions than the ones measured. hisab 3.7.0 and kiran 2.0.3 are on the same cyrius and can be taken when their phase comes. sigil 3.16.2 and patra 1.17.7 are on
cyrius 6.8, so joshua stays on 3.14.10 and 1.17.3 until the pin moves.

## P3 — Names that two libraries define

`scripts/port-fit.py --names` finds five. All were compared by reading, and the two definitions never disagree about a member that both have:

| Name | In | |
|---|---|---|
| `CircuitState` | t-ron, majra | other members in each |
| `Errno` | kavach, sigil | kavach has nine more. The numbers that both have are the same |
| `SysErrorKind` | kavach, sigil | other members in each |
| `DER_TAG_INTEGER`, `DER_TAG_SEQUENCE` | sigil, libro | the same numbers |

The first answer, of the day the plan was written, missed the second and third.

## P4 — Contacts and rays

`run.py p4_contacts hisab impetus/impetus-3d`. Seven bodies fall onto a floor: a ball, a box, a capsule and a hull, the last three also turned.

- **In the step in which a collision begins**, impetus has exactly one contact for the pair. Its normal is straight up or down, to the last bit. Its point is at the floor or in it, as deep as the
  body has come in that step (up to 38 mm at 6 m/s), and below the body: for the turned capsule at z = −0.48766, where its lowest point is.
- **No public call gives it.** kiran reads an internal list, and joshua will do the same in one place, marked `UPSTREAM(K6)`. A call is [asked
  for](https://github.com/MacCracken/impetus/blob/main/docs/development/issues/2027-01-01-joshua-where-do-two-bodies-touch.md).
- **Rays hit balls, boxes and capsules, also when they are turned.** They go through hulls, as in 0.2.0; it is on impetus's roadmap. But 0.2.0 made hulls of turned boxes and capsules, so rays went through those as
  well. That is gone.
- **A hull lies 32 mm deep in the floor**, and a box of the same size 10 mm. [Filed](https://github.com/MacCracken/impetus/blob/main/docs/development/issues/2027-01-01-joshua-a-hull-lies-deeper-than-a-box.md).

## P5 — JSON

`run.py p5_json`. What `#derive(Serialize)` writes for `NpcAction`, `MemoryEntry` and numbers up to 2⁶⁴ − 1 is what serde writes, and the same on three targets. Two things it can't write in the shape of 0.2.0, and there
is no option for a type that writes itself:

- **IDs**: a UUID is two numbers in an object, and not a text.
- **Free JSON** (`properties`, `payload`): a text in quotes, and not what it says.

Of the 85 types that 0.2.0 saves or sends, 53 have one of these, a value that may be missing or a table, or a type inside that has.

**Its readers are not safe for recordings:**

| Text | Read as |
|---|---|
| a memory without its `action` | a walk to (0, 0, 0) |
| `"tick": "seven"` | 0 |
| `"tick": -7` | 18446744073709551609 |
| `{"Move": {"x": 1}}` | a walk to (1, 0, 0) |
| anything after the end | nothing: it is passed over |
| an unknown action, or a key that stands twice | refused |

So M1 gets a writer and a strict reader of joshua's own, on bayan's tree (phase 1.2 built it without the tree: [0005](../adr/0005-json-straight-from-its-text.md)): every field is there, once, of its kind and in its range, or the text is refused with the place where it is wrong.

## P6 — Feelings

`run.py p6_feelings bhava/bhava-f64`. Ten minutes of feelings, twice in one program with a pause between them: the state and the relationships are the same byte for byte, and on three targets. Four functions of bhava's read the
clock: the two that make a state, and `stimulate` and `apply_trigger`. joshua sets the time after making a state, and calls `apply_trigger_at` and the mood's own `nudge`.

**The time has to be in whole microseconds.** bhava cuts the time between two calls down to them. With nanoseconds it loses two thirds of a microsecond in each tick.

| A joy of 0.8 with a half-life of 300 s, after 300 s | |
|---|---|
| exact | 0.4 |
| in one step | 0.4 |
| in 18,000 ticks, in microseconds | 0.4000000000002755, 5,000 ulp off |
| in 18,000 ticks, in nanoseconds | 0.40001109 |

The third row is what 0.2.0 does, only in f32. It is C11: joshua can keep the mood as of its last change and fade it once, when somebody asks, which gives the second row. How that goes with what NPCs feel in every tick, when they
see somebody, belongs to phase 6.1.

## P7 — Scripts

`run.py p7_script kavach/kavach-wasm`, with `WASMTIME` naming a `wasmtime.exe` for Windows. Two modules on wasmtime 52.0.1:

- **The call arrives on standard input**, with quotes, backslashes and letters beyond ASCII, and comes back unchanged.
- **A budget of steps stops a loop at the same place**: after 9 dots with 10 million steps and after 19 with 20 million, four times in a row and on three targets. By the clock that would depend on the machine and on what else it does.

So whether a script finishes no longer depends on the machine. It can still ask for the time and for random numbers, so what it answers remains an input that is recorded.
