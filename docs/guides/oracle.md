# The oracle

It says what a function of joshua has to give: the exact result, and which f32 or f64 is nearest to it. The port's tests take their expected values from here, and its accuracy is measured against
it ([0003](../adr/0003-one-error-limit.md)). It shares no code with the port, and nothing in it comes from what Rust printed.

You need Python 3, and for the second method the library MPFR (`libmpfr.so.6`, in the package `libmpfr6` on Debian and Ubuntu). No compiler.

## Ask for a value

```sh
python3 scripts/oracle/refs.py                      # lists the references, and the functions of 0.2.0 that each is for
python3 scripts/oracle/refs.py sim.time 3 20 1      # the results as they are stored: bits and decimal
```

A setting, such as the size of a cell or a speed, stands for the decimal that is written. It is of the kind `w` there; a place is of the kind `d`, and is the number that it is.

## How it is checked

| File in `scripts/oracle/` | What it is |
|---|---|
| `exact.py` | Exact fractions, and real numbers (√, ln, 2^x, sin, cos, atan2, π) as bounds that are proven and can be made as narrow as one likes. A result is rounded only when both bounds round to the same number. It is kiran's |
| `exact_check.py` | Holds `exact.py` against Python's own rounding, known digits and identities |
| `refs.py` | **The first method**: a reference for each function that computes a number, from its documentation or a cited source |
| `second.py` | **The second method**, with MPFR, with whole numbers, or with what Python does right by definition |
| `cross.py` | Holds the two against each other, on random input and on edges |
| `faults.py` | Plants a fault in one of the two, at least one for each reference, and sees whether `cross.py` notices each |
| `sweep.py` | Holds the port's own answers against the first method |
| `texts.py` | Holds how the port reads JSON against Python's own reader |
| `old.py` | What 0.2.0 computes, by its formulas, for the [register of conflicts](../development/conflicts.md). No value of the port comes from it |

The two agree when their results are the same to 2^-400 of their size and round to the same number. Whole numbers and decisions have to be equal.

What "by another way" means:

| Function | First method | Second method |
|---|---|---|
| Random numbers | step after step, as PCG documents it | all steps in one jump |
| Normal numbers | Box and Muller's formula | the logarithm to the base 2, and a sine in the place of the cosine |
| IDs of a seed | masks for the version and the variant | Python's `uuid` sets them |
| Walking | how long the way is that somebody has covered | tick after tick |
| Drives and steps of physics | one formula for all ticks | tick after tick |
| Who is within a radius | the sum of squares | the squares multiplied out |
| Cells of a grid | rounding down | looking for the cell by halving |
| The decimal of a setting | the one that Python writes | trying one digit after the other, and both neighbours of each length |
| Fleeing | sums of fractions | lengths and angles |
| A place somewhere around | sine and cosine | the tangent of half the angle |
| Turns | the formula for all three angles | Hamilton's product of three turns |
| The angles of a turn | from where the axes go | from the quaternion |

Where a function is a single operation there is little to do in another way: there the second method catches slips, and not a wrong source.

## Hold the port against it

The port answers through `tests/answers.cyr`. A new function gets its lines there, and the gate `truth` holds it to its reference. The ledger knows which functions are ported, so one without an answer
fails the gate. On aarch64, on Windows and with checked bounds the program gets the same calls, and its answers have to be the same to the last character.

```sh
cyrius build tests/answers.cyr build/answers
python3 scripts/oracle/sweep.py build/answers            # 200 random calls for each, the edges, and numbers of any size
python3 scripts/oracle/sweep.py build/answers 500 nav    # more of them, only for what begins with "nav"
```

A result is wrong when it is not one of the two numbers that the exact one lies between. The head of `sweep.py` describes how the two talk to each other.

### JSON

`texts.py` makes texts, right ones and spoilt ones, and has the same program read them. What a text says, and whether it is JSON at all, is for Python's `json` to say. What a number is, and how it is written, follows serde_json, as 0.2.0 does.

```sh
python3 scripts/oracle/texts.py build/answers 50000
```

## Add a reference

1. Write down in `refs.py` where the right value comes from, which functions of 0.2.0 it is for (none, `""`, for what only the port has), and the exact calculation
2. Write it again in `second.py`, from the source and not from `refs.py`
3. Give it random input in `CASES` of `cross.py`, and its edges in `EDGES`: where `<` and `<=` part, zero, nothing to divide by
4. Plant a fault in `faults.py`
5. Run `scripts/gates.sh oracle ledger`, and `scripts/ledger.py` to write the ledger anew

Each step that is left out fails a gate.

## What needs no reference

`PLAIN` in `scripts/ledger.py` names each function that gives a number and has no reference, with the reason: it passes on what it was given, or another library works it out. The steps of impetus, the ways of raasta, the drives of
jantu and the feelings of bhava are theirs. joshua's own part of them has one.

Texts, orders, events and errors are decided by the Rust tests and by what 0.2.0 documents. They are worked out by hand in the suites.
