#!/usr/bin/env python3
"""Holds the two methods of the oracle against each other: refs.py, in fractions and proven bounds, and second.py, with MPFR.

    scripts/oracle/cross.py [CASES] [NAME...]     so many random calls for each reference, 30 otherwise, and all edges

Numbers have to agree to 2^-400 of their size, and round to the same f32 or f64. Whole numbers and decisions have to be equal. CASES has the
input that a game has, and EDGES where something changes: exactly at a radius, nothing to walk, straight up. sweep.py uses both for the port."""
import math, random, sys
from fractions import Fraction as Q

from exact import F32, F64, _real
from refs import REFS, kinds, results

D = F64.text                                                                             # the f64 nearest to a decimal
S = F32.text
TOP = (1 << 64) - 1


def word():
    return random.getrandbits(64)


def number(size):
    """An f64 up to a size, as a game has them: sometimes whole, sometimes with a few digits, sometimes with all."""
    return F64.nearest(random.choice((Q(random.randint(-size, size)), Q(random.randint(-size * 1000, size * 1000), 1000), Q(random.uniform(-size, size)))))


def some(n, size=100):
    return [number(size) for _ in range(n)]


def above(size):
    """An f64 above 0."""
    return F64.nearest(abs(F64.value(number(size))) + Q(1, random.choice((1, 10, 1000))))


def single(size):
    return F32.nearest(F64.value(number(size)))


def rate():
    return random.choice((20, 30, 60, 60, 144, random.randint(1, 1000)))


def scale():
    return random.choice((D("1"), D("1"), D("2"), D("0.1"), above(10)))


def path(n):
    """Points no two of which that follow each other are the same."""
    out = some(3, 20)
    while len(out) < 3 * n:
        p = some(3, 20) if random.random() < 0.8 else [out[-3], out[-2], number(20)]
        out += p if p != out[-3:] else []
    return out


def at_an_edge():
    """A place, a centre and a radius that is the distance between them, or the nearest decimal to it."""
    if random.random() < 0.3:                                                            # the decimals meet exactly, and their f64s a hair beside
        sides = random.choice(((1, 2, 2, 3), (2, 3, 6, 7), (1, 4, 8, 9), (4, 4, 7, 9), (2, 6, 9, 11), (3, 4, 12, 13), (2, 5, 14, 15), (0, 3, 4, 5)))
        times = Q(random.randint(1, 999), random.choice((1, 10, 100, 1000))) * Q(10) ** random.choice((0, 0, 0, random.randint(-300, 290)))
        *p, r = (F64.nearest(random.choice((-1, 1)) * s * times) for s in sides)
        return p + [NONE] * 3 + [r & ~F64.sign]
    p = some(6, random.choice((1, 100, 100000)))
    far = math.sqrt(sum((float(F64.value(a)) - float(F64.value(b))) ** 2 for a, b in zip(p[:3], p[3:])))
    return p + [D(f"{far:.{random.choice((3, 6, 15, 16, 17))}g}")]


def quaternion():
    return [F64.nearest(Q(random.gauss(0, 1))) for _ in range(4)]


THREAT = "0.4 -0.4 -0.3 0.2".split()
FELT = "0.05 0.1 -0.1 0.02".split()


def threats():
    """A place, what is seen from there, and up to five threats, now and then right at the edge."""
    edge = at_an_edge()
    at, radius = (edge[:3], edge[6]) if random.random() < 0.3 else (some(3, 30), above(60))
    out = at + [radius, random.choice(THREAT), rate(), scale()] + (edge[3:6] if at == edge[:3] else [])
    return out + some(3 * random.randint(0 if len(out) > 7 else 1, 5), 30)


def feelers():
    """A mood, and up to nine others with theirs and the affinity. Now and then all numbers are short ones, whose sums are often halfway
    between two f64s, or they cancel each other out."""
    n = random.randint(1, 9)
    short = lambda: F64.nearest(Q(random.randint(-1000, 1000), random.choice((1000, 1024))))
    one = random.choice((short, lambda: number(1)))
    others = [one() for _ in range(2 * n)]
    if random.random() < 0.3:
        others += [b ^ F64.sign if k % 2 == 0 else b for k, b in enumerate(others)] + [one(), one()]
    return [one(), rate(), scale()] + others


CASES = {
    "rng.draw": lambda: [random.getrandbits(64), random.choice((0, random.getrandbits(63), random.randrange(9999))), random.randint(1, 300)],
    "rng.f64": lambda: [word()], "rng.f32": lambda: [word()],
    "rng.range": lambda: sorted(some(2), key=F64.value) + [word()], "rng.normal": lambda: [word()],
    "ids.entity": lambda: [random.getrandbits(64), random.randrange(10 ** random.randint(1, 18))],
    "ids.npc": lambda: [random.getrandbits(64), random.randrange(10 ** random.randint(1, 18))],
    "setting.written": lambda: [random.choice((number(100), above(10), random.getrandbits(64) & ~(1 << 62)))],
    "sim.dt": lambda: [rate(), scale()], "sim.time": lambda: [random.randrange(10 ** random.randint(1, 9)), rate(), scale()],
    "world.distance": lambda: some(6), "world.within": lambda: at_an_edge() if random.random() < 0.6 else some(6) + [above(150)],
    "text.tenths": lambda: [number(1000)],
    "npc.walk": lambda: [random.randint(1, 120), rate(), scale(), random.choice((D("3"), above(10)))] + path(random.randint(2, 5)),
    "editor.snap": lambda: [number(100), random.choice((D("1"), D("0.5"), D("0.1"), above(3)))],
    "nav.cell": lambda: some(4) + [random.choice((D("1"), D("0.5"), D("0.1"), above(3)))],
    "nav.centre": lambda: [random.randint(-999, 999), random.randint(-999, 999)] + some(2) + [above(3)],
    "nav.length": lambda: some(3 * random.randint(1, 8)), "nav.reached": lambda: some(4, 3) + [above(4)],
    "creature.drive": lambda: [F32.nearest(Q(random.random())), random.choice("0.06 0.03 0.02 -0.5 -0.2 -0.3 -0.44".split()), random.randint(0, 400), rate(), scale()],
    "creature.wander": lambda: some(3) + [word(), word()], "creature.flee": lambda: some(3, 30) + some(3 * random.randint(1, 4), 30),
    "creature.keeps_going": lambda: some(6, 30) + some(3 * random.randint(1, 3), 30),
    "feelings.grow": lambda: [random.choice(FELT), rate(), scale()], "feelings.threat": threats, "feelings.caught": feelers,
    "feelings.fade": lambda: [number(1), number(1), random.choice((D("300"), above(600))), random.randrange(9000), rate(), scale()],
    "body.rotation": lambda: some(3, 7), "engine.rotation": lambda: some(3, 7), "body.euler": quaternion,
    "body.steps": lambda: [random.randint(0, 400), rate(), scale(), random.choice((D("0.01"), F64.nearest(Q(1, 60)), above(1)))],
    "engine.nested": lambda: [single(50) for _ in range(3 * random.randint(1, 6))],
}
ONE, NONE, HALF = D("1"), D("0"), D("0.5")
AT = [ONE, D("2"), D("3")]
UP = F64.nearest(Q(1, 60))
EDGES = [
    ("rng.draw", [0, 0, 1]), ("rng.draw", [TOP, TOP, 1]), ("rng.draw", [42, 54, 6]), ("rng.draw", [0x61C8864680B583EB, 0, 1]),
    ("rng.draw", [42, 0x425e8b40fcc94881, 1]),                                                # a stream that would begin at 0
    # The states before the draws 2^64 - 1, 2^11 and 2^11 - 1: the largest number, the smallest, and 0
    ("rng.f64", [0]), ("rng.f64", [0x6a2b51650bc99dc4]), ("rng.f64", [0x220b1451b0a94cd9]), ("rng.f64", [0x74225d2a67aeb98c]),
    ("rng.f32", [0]), ("rng.f32", [TOP]), ("rng.f32", [(1 << 40) - 1]),
    ("rng.range", [D("10"), F64.nearest(10 + Q(1, 1 << 20)), TOP]), ("rng.range", [NONE, ONE, 0]), ("rng.range", [AT[0], AT[0], 7 << 50]),
    # A state of 0, one that draws the middle first, and one whose first point is in a corner, outside of the circle
    ("rng.normal", [0]), ("rng.normal", [1]), ("rng.normal", [0xf9f3c78e1c306081]), ("rng.normal", [0x59e0cb0b426cfebd]),
    ("ids.entity", [0, 0]), ("ids.entity", [TOP, 1]), ("ids.entity", [1983, (1 << 62) - 1]), ("ids.npc", [0, 0]), ("ids.npc", [TOP, 0]),
    ("rng.range", [D("-1"), ONE, 1 << 63]), ("rng.range", [D("-1"), ONE, (1 << 63) + (1 << 12)]), ("rng.range", [D("3"), ONE, TOP]), ("rng.range", [D("-1e-300"), NONE, TOP]),
    ("rng.range", [D("-1e308"), D("1e308"), 1 << 63]), ("rng.range", [1 << 63 | F64.infinity - 1, F64.infinity - 1, TOP]), ("rng.range", [1, 2, TOP]), ("rng.range", [1, F64.infinity - 1, 0]), ("rng.range", [1 << 63 | 1, NONE, 1 << 12]),
    ("rng.range", [D("-1e308"), 1, TOP]), ("rng.range", [D("-1e308"), D("3e-310"), TOP]),      # a huge end and a tiny one
    ("setting.written", [NONE]), ("setting.written", [1 << 63]), ("setting.written", [D("0.1")]), ("setting.written", [D("-300")]), ("setting.written", [1]), ("setting.written", [F64.infinity - 1]), ("setting.written", [D("1e23")]),
    ("setting.written", [F64.nearest(Q(1, 1 << 44))]), ("setting.written", [F64.nearest(Q(1, 1 << 25))]), ("setting.written", [F64.nearest(Q(1 << 53) + 2)]), ("setting.written", [UP]),     # where one of the neighbours is nearer, and between two decimals
    ("sim.dt", [1, ONE]), ("sim.dt", [60, D("0.1")]), ("sim.time", [0, 60, ONE]), ("sim.time", [0, 60, F64.nearest(Q(1, 3))]), ("sim.time", [3, 20, ONE]), ("sim.time", [1 << 53, 60, ONE]),
    ("world.distance", AT + AT), ("world.distance", [D("3"), NONE, NONE, NONE, D("4"), NONE]),
    ("world.within", [D("3"), NONE, NONE, NONE, D("4"), NONE, D("5")]),                        # exactly at the edge
    ("world.within", [D("0.1")] + [NONE] * 5 + [D("0.1")]), ("world.within", [D("4.8"), D("1.6"), D("-2.4")] + [NONE] * 3 + [D("5.6")]), ("world.within", AT + AT + [NONE]), ("world.within", AT + AT + [D("-1")]),
    ("world.within", [D("1e200")] + [NONE] * 5 + [D("1e160")]), ("world.within", [D("1e-170")] + [NONE] * 5 + [D("1e-200")]),
    ("text.tenths", [D("0.25")]), ("text.tenths", [D("0.35")]), ("text.tenths", [D("0.75")]), ("text.tenths", [D("-0.05")]), ("text.tenths", [NONE]),
    ("npc.walk", [10, 60, ONE, D("3")] + [NONE] * 3 + [HALF, NONE, NONE]),                      # arrives just now: C1
    ("npc.walk", [600, 60, ONE, D("0.3")] + [NONE] * 3 + [D("3"), NONE, NONE]), ("npc.walk", [599, 60, ONE, D("0.3")] + [NONE] * 3 + [D("3"), NONE, NONE]),
    ("npc.walk", [9, 60, ONE, D("3")] + [NONE] * 3 + [HALF, NONE, NONE]), ("npc.walk", [0, 60, ONE, D("3")] + [NONE] * 3 + AT),
    ("npc.walk", [50, 60, ONE, NONE] + [NONE] * 3 + AT), ("npc.walk", [20, 60, ONE, D("3")] + [NONE] * 3 + [NONE, D("5"), NONE]),   # straight up
    ("npc.walk", [400, 60, ONE, D("3")] + [NONE] * 3 + [ONE, NONE, NONE, ONE, NONE, D("-1")]),
    ("editor.snap", [HALF, ONE]), ("editor.snap", [D("-0.5"), ONE]), ("editor.snap", [D("2.5"), ONE]), ("editor.snap", [NONE, D("0.1")]), ("editor.snap", [D("0.3"), D("0.1")]), ("editor.snap", [D("1e22"), D("0.1")]),
    ("nav.cell", [D("101.5"), D("-0.5"), NONE, NONE, D("0.1")]), ("nav.cell", [D("-714"), D("7"), NONE, NONE, D("0.7")]), ("nav.cell", [ONE, D("-1"), ONE, NONE, ONE]), ("nav.cell", [D("1e300"), D("-1e300"), NONE, NONE, ONE]), ("nav.cell", [D("101.5"), D("0.610184448914905"), NONE, D("1.730184448914905"), D("0.08")]),     # a difference that is rounded away from its edge
    ("nav.centre", [0, -1, NONE, ONE, D("0.1")]), ("nav.centre", [12345, 678, D("-1234.5"), D("-67.75"), D("0.1")]),
    ("nav.length", AT), ("nav.length", AT + AT), ("nav.length", [v for k in range(100) for v in (D(f"{k * 30 + 5}e-2"), NONE, D(f"{k * k % 5 * 30 + 5}e-2"))]),
    ("nav.length", [NONE] * 3 + [D("3"), D("9"), D("4")]),
    ("nav.reached", [D("3"), NONE, NONE, D("4"), D("5")]), ("nav.reached", [NONE] * 5), ("nav.reached", [NONE] * 4 + [D("-1")]),
    ("creature.drive", [S("0.5"), "0.06", 300, 60, ONE]), ("creature.drive", [S("1"), "0.06", 9, 60, ONE]), ("creature.drive", [S("0.01"), "-0.5", 60, 60, ONE]),
    ("creature.wander", AT + [0, 0]), ("creature.wander", AT + [1 << 62, TOP]), ("creature.wander", AT + [1 << 63, 1 << 11]), ("creature.wander", AT + [3 << 62, 1 << 63]),
    ("creature.flee", AT + AT), ("creature.flee", AT + [NONE, D("2"), D("3"), D("2"), D("2"), D("3")]),      # right on top of it, and between two
    ("creature.flee", AT + [D("1.0001"), D("2"), D("3")]),
    ("creature.keeps_going", [NONE] * 3 + [D("5"), NONE, NONE, D("-1"), NONE, NONE]), ("creature.keeps_going", [NONE] * 3 + [D("6"), NONE, NONE, D("-1"), NONE, NONE]),
    ("creature.keeps_going", [NONE] * 3 + [D("-6"), NONE, NONE, D("-1"), NONE, NONE]), ("creature.keeps_going", AT + AT + AT),
    # Cosines of 0.753, 0.70007 and 0.6997
    ("creature.keeps_going", [NONE] * 3 + [D("8"), NONE, D("7"), D("-1"), NONE, NONE]), ("creature.keeps_going", [NONE] * 3 + [D("10"), NONE, D("10.2"), D("-1"), NONE, NONE]),
    ("creature.keeps_going", [NONE] * 3 + [D("10"), NONE, D("10.21"), D("-1"), NONE, NONE]),
    ("feelings.grow", ["0.05", 60, ONE]), ("feelings.grow", ["0.05", 20, ONE]), ("feelings.grow", ["-0.1", 144, D("2")]),                  # C14
    ("feelings.threat", AT + [D("50"), "0.4", 60, ONE] + AT), ("feelings.threat", [NONE] * 3 + [D("50"), "0.4", 60, ONE, D("50"), NONE, NONE]),
    ("feelings.threat", [NONE] * 3 + [D("50"), "0.4", 20, ONE, D("51"), NONE, NONE]), ("feelings.threat", [NONE] * 3 + [D("5"), "0.4", 20, ONE] + AT * 9),
    ("feelings.threat", [NONE] * 3 + [D("5.6"), "-0.3", 60, ONE, D("4.8"), D("1.6"), D("-2.4")]),                                       # a hair inside
    ("feelings.threat", [NONE] * 3 + [D("5.6"), "0.4", 60, ONE, D("5.5999999"), NONE, NONE]), ("feelings.threat", [NONE] * 3 + [D("5.6"), "0.4", 60, ONE, D("5.5999999999999"), NONE, NONE]),
    ("feelings.caught", [NONE, 60, ONE, D("0.8"), D("0.7")]), ("feelings.caught", [NONE, 20, ONE, D("0.8"), D("0.7")]), ("feelings.caught", [NONE, 60, ONE, D("0.8"), D("-0.7")]),
    ("feelings.caught", [NONE, 60, ONE, D("0.04"), ONE]), ("feelings.caught", [NONE, 60, ONE, D("0.05"), ONE]),                           # from 0.01 on
    ("feelings.caught", [D("-1"), 60, ONE] + [ONE] * 14), ("feelings.caught", [ONE, 60, ONE, D("0.1"), ONE, D("0.2"), ONE, D("-0.3"), ONE]),
    ("feelings.fade", [D("0.8"), NONE, D("300"), 18000, 60, ONE]), ("feelings.fade", [D("0.8"), D("0.1"), D("300"), 0, 60, ONE]),
    ("body.rotation", [NONE] * 3), ("engine.rotation", [NONE] * 3), ("body.rotation", [D("3.14159265358979323846"), NONE, NONE]),
    ("body.euler", [NONE, NONE, NONE, ONE]), ("body.euler", [HALF, HALF, D("-0.5"), HALF]), ("body.euler", [D("-0.5"), HALF, HALF, HALF]),   # straight up, straight down
    ("body.euler", [ONE, NONE, NONE, ONE]), ("body.euler", [NONE, D("2"), NONE, NONE]),
    ("body.steps", [114, 60, ONE, D("0.01")]), ("body.steps", [1, 60, ONE, UP]), ("body.steps", [60, 60, ONE, UP]), ("body.steps", [0, 60, ONE, UP]), ("body.steps", [1, 60, ONE, D("0.5")]),
    ("body.steps", [3, 4, ONE, D("0.25")]), ("body.steps", [2, 4, ONE, D("0.5")]),                # exactly now
    ("engine.nested", [S("0.1"), S("0.2"), S("0.3")]),
]


def setting(bits):
    """The decimal that an f64 stands for, by the second method."""
    from second import SECOND
    digits, power = SECOND["setting.written"](F64.value(bits))
    return digits * Q(10) ** power


def asked(name, bits):
    return [{"f": F32.value, "d": F64.value, "w": setting, "i": int, "s": Q}[k](b) for k, b in zip(kinds(REFS[name].args, len(bits)), bits)]


def differ(name, bits):
    """What is different between the two methods for one call, or None."""
    from second import SECOND                        # only here: whoever judges the port needs no MPFR
    a, b = results(name, bits), SECOND[name](*asked(name, bits))
    if len(a) != len(b):
        return f"{len(a)} results and {len(b)}"
    for n, (k, x, y) in enumerate(zip(kinds(REFS[name].out, len(a)), a, b)):
        if k == "i":
            if x != y:
                return f"[{n}] {x} and {y}"
            continue
        form = F32 if k == "f" else F64
        y = Q(y)
        low, high = _real(x - y).bounds(460)
        room = Q(1, 1 << 400) * max(abs(y), Q(1, 1 << 40))
        if max(abs(low), abs(high)) > room * (1 << 460):
            return f"[{n}] {form.show(form.nearest(x))} and {form.show(form.nearest(y))}, {float(Q(high, 1 << 460)):.3g} apart"
    return None


def main():
    from second import SECOND
    args = sys.argv[1:]
    count = int(args.pop(0)) if args and args[0].isdigit() else 30
    names = [n for n in REFS if not args or any(n.startswith(a) for a in args)]
    for what, missing in (("a second way", set(REFS) ^ set(SECOND)), ("input", set(REFS) ^ set(CASES)), ("edges", set(REFS) ^ {n for n, _ in EDGES})):
        if missing:
            sys.exit(f"FAILED: one of the two has no {what}: {', '.join(sorted(missing))}")
    random.seed(20270101)
    wrong = calls = 0
    for name in names:
        for bits in [b for n, b in EDGES if n == name] + [CASES[name]() for _ in range(count)]:
            calls += 1
            if said := differ(name, bits):
                wrong += 1
                if wrong <= 20:
                    print(f"{name}{tuple(bits)}: {said}")
    print(f"{len(names)} references, {calls} calls, {wrong} on which the two methods differ")
    sys.exit(wrong > 0)


if __name__ == "__main__":
    main()
