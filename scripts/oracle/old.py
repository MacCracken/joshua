#!/usr/bin/env python3
"""What 0.2.0 computes, to find where it parts from the oracle: its formulas in its own order, written off rust-old/ and the crates below it
(hisab 1.4.0, glam 0.29.3, bhava 2.1.0). Python's floats are f64 and round each operation as Rust's do; f32 is rounded to after each one. Sine,
cosine, logarithm and arc tangent are the C library's, which Rust's std calls as well. The Rust code itself is not run.

    scripts/oracle/old.py [CASES] [NAME...]       judges it as sweep.py judges the port, 200 random calls for each otherwise

It is there for the register of conflicts (docs/development/conflicts.md) and for nothing else: no value of the port comes from it."""
import math, random, struct, sys

from cross import CASES, EDGES  # noqa: F401 (sweep has them from there)
from exact import F32, F64
from refs import REFS, kinds
from sweep import calls, judge

INF, NAN = math.inf, math.nan
OLD = {}


def old(name):
    def keep(work):
        OLD[name] = work
        return work
    return keep


def f32(x):
    """An f64 as the nearest f32."""
    try:
        return struct.unpack("f", struct.pack("f", x))[0]
    except OverflowError:
        return math.copysign(INF, x)


def div(a, b):
    if b == 0:
        return NAN if a == 0 or a != a else math.copysign(INF, a) * math.copysign(1, b)
    return a / b


def dot(a, b): return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
def minus(a, b): return [x - y for x, y in zip(a, b)]
def triples(n): return [list(n[i:i + 3]) for i in range(0, len(n), 3)]


# Random numbers are tyche's since 3.1 (D15), and the references know those. What 0.2.0 made of PCG32's draws of 32 bits was compared in phase
# 0.5, and is in the register: C3, C4 and C6.


for _name in ("ids.entity", "ids.npc"):
    OLD[_name] = REFS[_name].work                              # whole numbers as well


@old("sim.dt")
def _(rate, scale): return [scale / float(rate)]


@old("sim.time")
def _(ticks, rate, scale): return [float(ticks) * (scale / float(rate))]


@old("world.distance")
def _(*p):
    d = minus(p[:3], p[3:])
    return [math.sqrt(dot(d, d))]


@old("world.within")
def _(*a):
    d = minus(a[:3], a[3:6])
    return [int(a[6] >= 0.0 and dot(d, d) <= a[6] * a[6])]


@old("npc.walk")
def _(ticks, rate, scale, speed, *points):
    at, *ahead = triples(points)
    yaw = None
    for _ in range(ticks):
        left = speed * (scale / float(rate))
        while left > 0.0 and ahead:
            way = minus(ahead[0], at)
            if way[0] != 0.0 or way[2] != 0.0:
                yaw = math.atan2(-way[0], -way[2])
            far = math.sqrt(dot(way, way))
            if far <= left:
                at, left = ahead.pop(0), left - far
            else:
                by = left / far
                at, left = [a + w * by for a, w in zip(at, way)], 0.0
    return [*at, int(yaw is not None), yaw if yaw is not None else 0.0, len(ahead)]


@old("editor.snap")
def _(x, spacing):
    q = div(x, spacing)
    if not math.isfinite(q):
        return [q * spacing]
    whole = math.floor(abs(q))
    return [math.copysign(whole + (abs(q) - whole >= 0.5), q) * spacing]


@old("nav.cell")
def _(x, z, ox, oz, cell):
    def one(p, o):
        q = div(p - o, cell)
        return 0 if q != q else max(-1 << 31, min((1 << 31) - 1, math.floor(q) if math.isfinite(q) else (1 << 40) * (1 if q > 0 else -1)))
    return [one(x, ox), one(z, oz)]


@old("nav.centre")
def _(x, z, ox, oz, cell): return [ox + (float(x) + 0.5) * cell, oz + (float(z) + 0.5) * cell]


@old("nav.length")
def _(*n):
    p, total = triples(n), -0.0
    for a, b in zip(p, p[1:]):
        total += math.hypot(b[0] - a[0], b[2] - a[2])
    return [total]


@old("nav.reached")
def _(x, z, tx, tz, near):
    dx, dz = tx - x, tz - z
    return [int(math.sqrt(dx * dx + dz * dz) <= near)]


@old("creature.drive")
def _(level, rate, ticks, hz, scale):
    secs = f32(scale / float(hz))
    step = f32(f32(float(rate)) * secs)
    for _ in range(ticks):
        level = min(max(f32(level + step), 0.0), 1.0)
    return [min(max(level, 0.0), 1.0)]


@old("creature.wander")
def _(x, y, z, a, b):
    angle = between(0.0, math.tau, a >> 32)              # a draw of PCG32 had 32 bits
    far = between(12.0 / 3.0, 12.0, b >> 32)
    return [x + math.cos(angle) * far, y + 0.0 * far, z + math.sin(angle) * far]


def away_from(at, threats):
    away = [0.0, 0.0, 0.0]
    for t in threats:
        way = minus(at, t)
        way[1] = 0.0
        by = max(dot(way, way), 1e-6)
        away = [a + w / by for a, w in zip(away, way)]
    by = div(1.0, math.sqrt(dot(away, away)))
    return [a * by for a in away] if math.isfinite(by) and by > 0.0 else None


@old("creature.flee")
def _(*n):
    at, *threats = triples(n)
    away = away_from(at, threats)
    return [*at, 0] if away is None else [*(a + w * 15.0 for a, w in zip(at, away)), 1]


@old("creature.keeps_going")
def _(*n):
    at, to, *threats = triples(n)
    away = away_from(at, threats)
    way = minus(to, at)
    far = math.sqrt(dot(way, way))
    if away is None or not far > 15.0 / 3.0:
        return [0]
    by = 1.0 / far
    return [int(dot([w * by for w in way], away) > 0.7)]


@old("feelings.grow")
def _(strength, rate, scale):
    """The same in every tick, however long it is."""
    return [min(max(f32(float(strength)), -1.0), 1.0)]


@old("feelings.threat")
def _(x, y, z, radius, strength, rate, scale, *threats):
    mood = 0.0
    for p in triples(threats):
        way = minus(p, (x, y, z))
        far = math.sqrt(dot(way, way))
        if far <= radius:
            near = f32(1.0 - f32(div(far, radius)))
            mood = min(max(f32(mood + f32(f32(float(strength)) * (near if near > 0.0 else 0.0))), -1.0), 1.0)
    return [mood]


@old("feelings.caught")
def _(mood, rate, scale, *others):
    """In f32, one after the other, and the same in every tick, however long it is."""
    caught = 0.0
    for a, b in zip(others[::2], others[1::2]):
        a, b = f32(a), f32(b)
        caught = min(max(f32(caught + f32(f32(a * f32(0.25 * abs(b))) * (-1.0 if b < 0.0 else 1.0))), -1.0), 1.0)
    if not abs(caught) > f32(0.01):
        return [f32(mood)]
    return [min(max(f32(f32(mood) + caught), -1.0), 1.0)]


@old("feelings.fade")
def _(mood, baseline, half_life, ticks, rate, scale):
    """In f32, tick after tick, with the time cut to whole microseconds."""
    mood, baseline = f32(mood), f32(baseline)
    secs = scale / float(rate)
    last = 0
    for t in range(1, ticks + 1):
        now = int(float(t) * secs * 1e6)
        gone = (now - last) / 1e6
        if gone <= 0.0:
            continue
        last = now
        by = f32(1.0 - f32(math.pow(2.0, -gone / half_life)))
        mood = min(max(f32(mood + f32(f32(baseline - mood) * by)), -1.0), 1.0)
    return [mood]


def times(a, b):
    x0, y0, z0, w0 = a
    x1, y1, z1, w1 = b
    return [w0 * x1 + x0 * w1 + y0 * z1 - z0 * y1, w0 * y1 - x0 * z1 + y0 * w1 + z0 * x1, w0 * z1 + x0 * y1 - y0 * x1 + z0 * w1, w0 * w1 - x0 * x1 - y0 * y1 - z0 * z1]


@old("body.rotation")
def _(pitch, yaw, roll):
    if pitch == 0.0 and yaw == 0.0:
        return [0.0, 0.0, math.sin(roll * 0.5), math.cos(roll * 0.5)]
    return times(times([0.0, math.sin(yaw * 0.5), 0.0, math.cos(yaw * 0.5)], [math.sin(pitch * 0.5), 0.0, 0.0, math.cos(pitch * 0.5)]), [0.0, 0.0, math.sin(roll * 0.5), math.cos(roll * 0.5)])


def carried(q, v):
    b, w = q[:3], q[3]
    square, along = dot(b, b), dot(v, b) * 2.0
    c = [b[1] * v[2] - v[1] * b[2], b[2] * v[0] - v[2] * b[0], b[0] * v[1] - v[0] * b[1]]
    return [v[k] * (w * w - square) + b[k] * along + c[k] * (w * 2.0) for k in range(3)]


@old("body.euler")
def _(*q):
    n = math.sqrt(q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3])
    q = [div(v, n) for v in q]
    if not all(map(math.isfinite, q)):
        return [NAN] * 3
    x, y, z = (carried(q, [float(i == k) for i in range(3)]) for k in range(3))
    pitch = math.asin(min(max(-z[1], -1.0), 1.0))
    if abs(z[1]) > 1.0 - 1e-12:
        return [pitch, math.atan2(-x[2], x[0]), 0.0]
    return [pitch, math.atan2(z[0], z[2]), math.atan2(x[1], y[1])]


@old("body.steps")
def _(ticks, rate, scale, step):
    left, done = 0.0, 0
    for _ in range(ticks):
        dt = scale / float(rate)
        fit = math.floor((left + dt) / step + 1e-6)
        left, done = max(left + dt - float(fit) * step, 0.0), done + fit
    return [done]


@old("engine.nested")
def _(*n):
    at = [0.0, 0.0, 0.0]
    for p in triples(n):
        at = [a + b for a, b in zip(at, p)]
    return at


def words(name, bits):
    args = [{"f": lambda b: float(F32.value(b)), "d": lambda b: float(F64.value(b)), "w": lambda b: float(F64.value(b)), "i": int, "s": str}[k](b) for k, b in zip(kinds(REFS[name].args, len(bits)), bits)]
    out = OLD[name](*args)
    pack = {"d": lambda x: struct.unpack(">Q", struct.pack(">d", x))[0], "f": lambda x: struct.unpack(">I", struct.pack(">f", x))[0], "i": lambda x: int(x) & (1 << 64) - 1}
    return " ".join(f"{k}:{pack[k](float(x) if k != 'i' else x):x}" for k, x in zip(kinds(REFS[name].out, len(out)), out))


def main():
    random.seed(20270103)
    args = sys.argv[1:]
    count = int(args.pop(0)) if args and args[0].isdigit() else 200
    names = [n for n in OLD if not args or any(n.startswith(a) for a in args)]
    jobs = calls(names, count)
    judge(jobs, [words(n, b) for _, n, b in jobs])


if __name__ == "__main__":
    main()
