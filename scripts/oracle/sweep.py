#!/usr/bin/env python3
"""Holds the port's own answers against the oracle.

    scripts/oracle/sweep.py PROGRAM [CASES] [NAME...]    all references, or those whose names begin with one of these
    scripts/oracle/sweep.py --self-test                  whether it lets exact answers pass, and none that is a step off
    scripts/oracle/sweep.py --calls [CASES]              prints the calls, to hold two programs against each other

PROGRAM (tests/answers.cyr) reads lines with a reference's name and its arguments, and answers each with the results, or with - if it has no
such function. Arguments and results are kind:word, and a word is the 64 bits of it in hexadecimal digits: f:3f800000 d:3ff0000000000000
i:7 i:ffffffffffffffff, which is -1. A setting is an f64 as well, w:3fb999999999999a, and stands for the decimal 0.1. A decimal stands as
it is, s:0.06.

It gets CASES random calls for each (200 otherwise) of the input that a game has, the edges of cross.py, and for what takes numbers of any
size the whole range of f64. A result is wrong if it is more than 1 ulp off, which is to say that it is neither of the two numbers that the
exact one lies between, or if a whole number or a decision is another one. Exit code 1 if there is any, or if a reference has no answer
whose function the ledger says is ported."""
import collections, os, random, subprocess, sys
from fractions import Fraction as Q

from cross import CASES, EDGES, rate, word
from exact import F32, F64, _exactly
from refs import REFS, kinds, results, written

WORD = (1 << 64) - 1


def wild(n):
    """Finite f64s of any size, near each other or not."""
    middle, width = random.randrange(-900, 900), random.choice((3, 60, 120))
    return [F64.nearest(Q(random.choice((-1, 1)) * random.getrandbits(53)) * Q(2) ** (middle + random.randint(-width, width) - 52)) for _ in range(n)]


def positive(n):
    return [b & ~F64.sign or 1 for b in wild(n)]


def cancelling():
    """A range and a draw that meet next to 0, where nearly all digits cancel out."""
    all_ = 1 << 52
    high, d = positive(1)[0], random.choice((random.getrandbits(52), random.randrange(1, 9), all_ - random.randrange(1, 9))) or 1
    low, drawn = F64.nearest(-F64.value(high) * Q(d, all_ - d)), d << 12 | random.getrandbits(12)
    return [low + random.randint(-2, 2), high, drawn] if F64.finite(low + 2) else [F64.sign | high, high, drawn]


def far_walk():
    """A walk at any size there is, along an axis now and then, where the nearest number is a tie between two."""
    size, n = Q(2) ** random.randint(-1000, 1000), random.randint(2, 4)
    points = [[F64.nearest(size * Q(random.uniform(-1, 1))) for _ in range(3)] for _ in range(n)]
    if random.random() < 0.5:
        for a, b in zip(points, points[1:]):
            k = random.randrange(3)
            b[:] = [F64.nearest(F64.value(x) + (size * Q(random.randint(1, 40), 20) if i == k else 0)) for i, x in enumerate(a)]
    return [random.randint(1, 60), rate(), F64.text("1"), F64.nearest(size * Q(random.randint(1, 60), 20))] + [x for p in points for x in p]


def long_fade():
    """A fade of up to some 4,000 half-lives, where nothing is left that an f64 can hold, between any two moods."""
    near = lambda: F64.nearest(Q(random.choice((-1, 1)) * random.getrandbits(53), 1 << 53 + random.choice((0, 0, 1, 60, 900))))
    ticks, hz = random.getrandbits(random.randint(1, 62)) or 1, rate()
    half = F64.nearest(Q(ticks, hz) * Q(random.getrandbits(53) + 1, 1 << random.randint(43, 64)))
    return [near(), near(), half, ticks, hz, F64.text("1")]


def anywhere_around():
    """A place and up to four threats, of any size and as near to each other as any two places are."""
    return wild(3 * random.randint(2, 5))


def side():
    """The side of a cell: a decimal of a few digits or of all, or a number of any size."""
    digits = random.choice((1, 1, 2, 3, 15, 17))
    some_ = lambda: F64.text(f"{random.randrange(1, 10 ** digits)}e{random.randint(-digits - 2, 3 - digits)}")
    return random.choice((some_, some_, some_, lambda: positive(1)[0]))()


def at_cells():
    """Two places at the edges of cells, or a hair beside them, from a corner that is a short number, or 0, or any other."""
    cell = side()
    size, found = written(cell), []
    for _ in range(2):
        corner = random.choice((0, F64.nearest(size * random.randint(-999, 999)), F64.nearest(Q(random.randint(-9999, 9999), random.choice((1, 10, 128)))), F64.nearest(size * Q(random.uniform(-99, 99)))))
        n = random.choice((random.randint(-50, 50), random.randint(-2 ** 31, 2 ** 31)))
        at = F64.nearest(F64.value(corner) + n * size)
        found.append((at + random.choice((-2, -1, 0, 0, 0, 1, 2)) if 2 < at & ~F64.sign < F64.infinity - 2 else at, corner))
    return [found[0][0], found[1][0], found[0][1], found[1][1], cell]


def far_cells():
    """Any two cells that there are, now and then with their middles next to 0, where all digits cancel each other out, or some of them."""
    cell = side()
    size = written(cell)
    cells = [random.choice((random.randint(-99, 99), random.randint(-2 ** 31, 2 ** 31 - 1))) for _ in range(2)]
    some_ = lambda n: F64.nearest(-(n + Q(1, 2)) * size * (1 + Q(random.uniform(-1, 1)) / 2 ** random.randint(1, 50)))
    corners = [random.choice((some_(n), some_(n), F64.nearest(-(n + Q(1, 2)) * size), F64.nearest(-size * n), wild(1)[0], 0)) for n in cells]
    return cells + corners + [cell]


def long_way():
    """A way through the middles of a hundred cells, as a navigator finds it, with any two places at its ends."""
    size, x, z, out = written(side()), random.randint(-50, 50), random.randint(-50, 50), []
    for _ in range(random.randint(50, 120)):
        out += [F64.nearest((x + Q(1, 2)) * size), 0, F64.nearest((z + Q(1, 2)) * size)]
        x, z = x + random.randint(-1, 1), z + random.randint(-1, 1)
    return [F64.nearest(x * size), 0, F64.nearest(size * Q(random.uniform(-50, 50)))] + out


RANGE = {
    "creature.flee": anywhere_around, "creature.keeps_going": lambda: wild(3) + anywhere_around(),
    "creature.wander": lambda: wild(3) + [word(), word()],
    "creature.drive": lambda: [F32.nearest(Q(random.random()) ** random.choice((1, 9, 40))), random.choice("0.06 -0.5 -0.2 -0.44".split()), random.randint(0, 3000), rate(), F64.nearest(Q(random.random()) * Q(10) ** random.randint(-9, 2))],
    "feelings.fade": long_fade,
    "npc.walk": far_walk,
    "rng.range": lambda: random.choice((cancelling, lambda: sorted(wild(2), key=F64.value) + [word()]))(), "setting.written": lambda: wild(1), "sim.dt": lambda: [rate()] + positive(1),
    "sim.time": lambda: [random.getrandbits(53), rate()] + positive(1),
    "world.distance": lambda: wild(6), "world.within": lambda: wild(6) + wild(1), "editor.snap": lambda: wild(1) + positive(1),
    "nav.cell": lambda: random.choice((at_cells, at_cells, lambda: wild(4) + positive(1)))(), "nav.centre": far_cells, "nav.length": lambda: random.choice((long_way, lambda: wild(9)))(), "nav.reached": lambda: wild(5),
    "body.euler": lambda: wild(4),
}


def calls(names, count):
    """[(where the input is from, the reference, its arguments)]"""
    jobs = [("game", n, CASES[n]()) for n in names for _ in range(count)]
    jobs += [("edge", n, a) for n, a in EDGES if n in names]
    return jobs + [("range", n, RANGE[n]()) for n in names if n in RANGE for _ in range(count)]


def form(kind):
    return F32 if kind == "f" else F64


def told(jobs, off):
    """What a program would answer that is always exact, or always just past the limit."""
    lines = []
    for _, name, bits in jobs:
        words = []
        exact = results(name, bits)
        for k, x in zip(kinds(REFS[name].out, len(exact)), exact):
            if k == "i":
                words.append(f"i:{x + off & WORD:x}")
                continue
            f = form(k)
            b = f.nearest(x)
            if off:                                  # one step up from the upper neighbour, or down from the lower one
                b = f.around(x)[1]
                b = b + 1 if not b & f.sign and b < f.infinity - 1 else f.around(x)[0] - 1 if not b & f.sign else b - 1 if b != f.sign else 1
            words.append(f"{k}:{b:x}")
        lines.append(" ".join(words))
    return lines


def text_of(jobs):
    word = lambda k, b: f"s:{b}" if k == "s" else f"{k}:{b & WORD:x}"
    return "".join(f"{n} {' '.join(word(k, b) for k, b in zip(kinds(REFS[n].args, len(a)), a))}\n" for _, n, a in jobs)


def ask(program, jobs):
    r = subprocess.run([program], input=text_of(jobs), stdout=subprocess.PIPE, text=True)
    if r.returncode:
        sys.exit(f"{program} ends with {r.returncode}")
    return r.stdout.splitlines()


def far(f, bits, x):
    """How far a finite number is from the exact one, in ulps of the exact one's binade."""
    if not f.finite(bits):
        return float("inf")
    e = max((f.around(x)[0] & ~f.sign) >> f.m, 1)
    away = (f.value(bits) - x) / Q(2) ** (e - f.bias)
    if not _exactly(away):
        a, b = away.bounds(40)
        away = Q(a + b, 1 << 41)
    return abs(float(away)) if abs(away) < 10 ** 300 else float("inf")


def judge(jobs, lines, quiet=False):
    """Prints what is wrong with the answers. Returns (the references that have none, how many calls were wrong)."""
    if len(lines) != len(jobs):
        sys.exit(f"{len(lines)} answers to {len(jobs)} calls")
    rows, silent = collections.OrderedDict(), set()
    for (where, name, bits), line in zip(jobs, lines):
        if line == "-":
            silent.add(name)
            continue
        row = rows.setdefault((where, name), dict(calls=0, wrong=0, worst=0.0, other=0, shown=None))
        row["calls"] += 1
        exact, words = results(name, bits), line.split()
        want = kinds(REFS[name].out, len(exact))
        if [w[:2] for w in words] != [k + ":" for k in want]:
            sys.exit(f"{name}: {line}, and the reference has {want}")
        bad = False
        for n, (k, word, x) in enumerate(zip(want, words, exact)):
            got = int(word[2:], 16)
            if k == "i":
                if got == x & WORD:
                    continue
                note, size = f"[{n}] {got} for {x}", float("inf")
                row["other"] += not bad
            else:
                f = form(k)
                if f.within(got, x):
                    continue
                size = far(f, got, x)
                note = f"[{n}] {f.show(got)} for {f.show(f.nearest(x))}"
            bad = True
            if row["shown"] is None or size > row["worst"]:
                row["shown"] = (note, bits)
            row["worst"] = max(row["worst"], size)
        row["wrong"] += bad
    total = 0
    for (where, name), r in rows.items():
        total += r["wrong"]
        line = f"{where:6}{name:24}{r['calls']:6} calls{r['wrong']:6} wrong"
        if r["wrong"]:
            note, bits = r["shown"]
            shown = [b if k in "is" else float(form(k).value(b)) for k, b in zip(kinds(REFS[name].args, len(bits)), bits)]
            line += f"   worst {r['worst']:.4g} ulp" + (f", {r['other']} other decisions" if r["other"] else "") + f"\n        {note}\n        from {str(shown)[:300]}"
        if not quiet:
            print(line)
    return silent, total


def due():
    """The references of functions that the ledger has as ported, or whose phase is done, and of those that only the port has: these come with
    their functions."""
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    import ledger
    (items, _), (done, _), phases = ledger.everything(), ledger.ported(), ledger.plan()
    have = {(i.file, i.name) for i in items if i.kind == "item" and (phases.get(i.phase) or (i.kind, i.file, i.name) in done)}
    return {r.name for r in REFS.values() if not r.rust or have & set(r.rust)}


def main():
    random.seed(20270102)
    args = sys.argv[1:]
    if args == ["--self-test"]:
        jobs = calls(list(REFS), 20)
        silent, wrong = judge(jobs, told(jobs, 0), quiet=True)
        if wrong or silent:
            sys.exit("FAILED: the judge refuses exact answers")
        for where, name, bits in jobs:
            one = [(where, name, bits)]
            if judge(one, told(one, 1), quiet=True)[1] != 1:
                sys.exit(f"FAILED: the judge lets {name}{tuple(bits)} pass, a step past the limit")
        print(f"the judge: {len(jobs)} exact answers pass, and as many that are a step off don't")
        return
    if not args:
        sys.exit(__doc__)
    if args[0] == "--calls":
        print(text_of(calls(list(REFS), int(args[1]) if args[1:] else 20)), end="")
        return
    program = args.pop(0)
    count = int(args.pop(0)) if args and args[0].isdigit() else 200
    names = [n for n in REFS if not args or any(n.startswith(a) for a in args)]
    jobs = calls(names, count)
    silent, wrong = judge(jobs, ask(program, jobs))
    late = sorted(silent & due())
    if late:
        print(f"ported, and without an answer: {', '.join(late)}")
    print(f"{len(names) - len(silent)} of {len(names)} references answered, {len(jobs)} calls, {wrong} wrong")
    sys.exit(bool(wrong or late))


if __name__ == "__main__":
    main()
