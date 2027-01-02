"""The second method: the same functions as refs.py, each worked out by another way, with GNU MPFR (libmpfr.so.6) at 640 binary digits, with
whole numbers, or with what Python's own floats do right by definition. It shares nothing with refs.py but the names and the arguments, and was
written from the documentation of 0.2.0 and the cited sources.

SECOND[name] takes fractions and whole numbers, and gives fractions and whole numbers back. A number of MPFR's comes back as the fraction it
is, so its error is that of the last digits. cross.py allows for it.
"""
import ctypes, math, uuid
from decimal import Decimal
from fractions import Fraction as Q

DIGITS, NEAREST = 640, 0
CLOSE = Q(1, 1 << 500)                               # two numbers of a walk that are this near to each other are the same
try:
    lib = ctypes.CDLL("libmpfr.so.6")
except OSError as e:
    raise SystemExit(f"second.py: there is no libmpfr.so.6 ({e})")


class Struct(ctypes.Structure):
    _fields_ = [("prec", ctypes.c_long), ("sign", ctypes.c_int), ("exp", ctypes.c_long), ("digits", ctypes.c_void_p)]


lib.mpfr_get_str.restype = ctypes.c_void_p
lib.mpfr_get_str.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_long), ctypes.c_int, ctypes.c_size_t, ctypes.c_void_p, ctypes.c_int]
lib.mpfr_free_str.argtypes = [ctypes.c_void_p]


class M:
    """A number of MPFR's."""

    def __init__(self, x=0):
        self.v = Struct()
        lib.mpfr_init2(ctypes.byref(self.v), ctypes.c_long(DIGITS))
        x = Q(x)
        lib.mpfr_set_str(ctypes.byref(self.v), b"%x" % x.numerator if x >= 0 else b"-%x" % -x.numerator, 16, NEAREST)
        if x.denominator != 1:
            d = M(x.denominator)
            lib.mpfr_div(ctypes.byref(self.v), ctypes.byref(self.v), ctypes.byref(d.v), NEAREST)

    def __del__(self):
        lib.mpfr_clear(ctypes.byref(self.v))

    def __float__(self):
        return float(self.q())

    def q(self):
        """The fraction that it is."""
        e = ctypes.c_long()
        p = lib.mpfr_get_str(None, ctypes.byref(e), 16, 0, ctypes.byref(self.v), NEAREST)
        text = ctypes.string_at(p).decode()
        lib.mpfr_free_str(p)
        digits = text.lstrip("-")
        assert digits[0] != "@", "infinity and NaN are no numbers"
        return Q(int(digits, 16) * (-1 if text[0] == "-" else 1)) * Q(16) ** (e.value - len(digits))


def call(name, *args):
    """A function of MPFR's with one or more arguments and one result."""
    out, args = M(), [a if isinstance(a, M) else M(a) for a in args]
    getattr(lib, "mpfr_" + name)(ctypes.byref(out.v), *(ctypes.byref(a.v) for a in args), NEAREST)
    return out


def add(a, b): return call("add", a, b)
def sub(a, b): return call("sub", a, b)
def mul(a, b): return call("mul", a, b)
def div(a, b): return call("div", a, b)


def circle():
    out = M()
    lib.mpfr_const_pi(ctypes.byref(out.v), NEAREST)
    return out


def triples(numbers):
    return [numbers[i:i + 3] for i in range(0, len(numbers), 3)]


SECOND = {}


def second(name):
    def keep(work):
        SECOND[name] = work
        return work
    return keep


def shifted():
    """A step of xorshift64 as a matrix over the field of two elements: for each bit of the state, the word that it turns into. Marsaglia's
    (I + L^13)(I + R^7)(I + L^17)."""
    out = []
    for bit in range(64):
        on = {bit}
        for far in (13, -7, 17):
            on = on ^ {b + far for b in on if 0 <= b + far < 64}
        out.append(sum(2 ** b for b in on))
    return out


def turn(matrix, word):
    """A matrix times a word: the sum without carry of the columns whose bit is set."""
    out = 0
    for bit, digit in enumerate(reversed(format(word, "b"))):
        if digit == "1":
            out ^= matrix[bit]
    return out


def later(word, steps):
    """The state some steps on, by squaring the matrix."""
    matrix, word = shifted(), word if word else 1
    while steps:
        if steps % 2:
            word = turn(matrix, word)
        matrix, steps = [turn(matrix, column) for column in matrix], steps // 2
    return word


@second("rng.draw")
def _(seed, stream, nth):
    """SplitMix64 goes -stream steps on from the output of the seed: its number -1 - stream, counted from 0."""
    begin = split_mix(split_mix(seed), -stream % 2 ** 64)
    state = later(begin, nth)
    return [state // 2 ** 32, state]


@second("rng.f64")
def _(state):
    return [Q(float(later(state, 1) // 2 ** 11) * 2.0 ** -53)]   # 53 digits fit into a float: nothing is rounded


@second("rng.f32")
def _(draw):
    return [Q(int(format(draw, "064b")[:24], 2), 2 ** 24)]


@second("rng.range")
def _(low, high, draw):
    """How much of each end is in it."""
    part = int(format(draw, "064b")[:52], 2)
    return [(high * part + low * (2 ** 52 - part)) / 2 ** 52, 1 if high - low > 0 else 0]


@second("rng.normal")
def _(state):
    """In Python's floats, which round each operation as binary64 is defined to, with MPFR's logarithm rounded to one of them."""
    while True:
        state = later(state, 1)
        x = state // 2 ** 11 * 2.0 ** -52 - 1.0
        state = later(state, 1)
        y = state // 2 ** 11 * 2.0 ** -52 - 1.0
        s = x * x + y * y
        if s != 0.0 and s < 1.0:
            return [Q(x * math.sqrt(-2.0 * float(call("log", Q(s)).q()) / s)), state]


def split_mix(z, steps=1):
    """SplitMix64 as its authors wrote it in Java, with the digits of a word taken apart and put together."""
    keep = lambda n: int(format(n, "b")[-64:], 2)
    z = keep(z + steps * 11400714819323198485)
    z = keep((z ^ z // 2 ** 30) * 13787848793156543929)
    z = keep((z ^ z // 2 ** 27) * 10723151780598845931)
    return z ^ z // 2 ** 31


def uuid_of(seed, index):
    """Python's uuid sets the digits for the version and the variant."""
    high = split_mix(seed)
    low = index ^ split_mix(high) // 4
    made = uuid.UUID(bytes=high.to_bytes(8, "big") + low.to_bytes(8, "big"), version=4)
    return [made.int // 2 ** 64, made.int % 2 ** 64]


@second("ids.entity")
def _(seed, index):
    return uuid_of(seed, index)


@second("ids.npc")
def _(seed, index):
    return uuid_of(2 ** 64 - 1 - seed, index)


def shortest(x):
    """(digits, power) of the decimal with the fewest digits that is read as the f64 x, above 0: one digit after the other, and of each length
    the two around it, the nearer one first. Beside a power of two the nearer one can be read as another number, and the other one not."""
    far = math.floor(math.log10(x)) + 1                          # may be one off, which the first lengths make up for
    for n in range(20):
        power = far - n
        low = math.floor(Q(x) / Q(10) ** power)
        for digits in sorted((low, low + 1), key=lambda d: (abs(d * Q(10) ** power - Q(x)), d % 2)):
            if digits and float(f"{digits}e{power}") == x:
                return digits, power


@second("setting.written")
def _(x):
    if x == 0:
        return [0, 0]
    digits, power = shortest(float(abs(x)))
    while digits % 10 == 0:
        digits, power = digits // 10, power + 1
    return [digits if x > 0 else -digits, power]


@second("sim.dt")
def _(rate, scale):
    return [div(scale, rate).q()]


@second("sim.time")
def _(ticks, rate, scale):
    """Whole seconds, and the ticks that are left."""
    return [add(mul(ticks // rate, scale), div(mul(ticks % rate, scale), rate)).q()]


@second("world.distance")
def _(*p):
    return [call("hypot", call("hypot", p[0] - p[3], p[1] - p[4]), p[2] - p[5]).q()]


@second("world.within")
def _(*a):
    """|p|² - 2 p·c + |c|² against r², in whole numbers over one denominator."""
    d = math.lcm(*(x.denominator for x in a))
    px, py, pz, cx, cy, cz, r = (x.numerator * (d // x.denominator) for x in a)
    return [1 if r >= 0 and px * px + py * py + pz * pz - 2 * (px * cx + py * cy + pz * cz) + cx * cx + cy * cy + cz * cz <= r * r else 0]


@second("text.tenths")
def _(x):
    """Python writes a float with one digit to the nearest, and to the even one of two."""
    return [int(Decimal(format(float(x), ".1f")).scaleb(1))]


@second("npc.walk")
def _(ticks, rate, scale, speed, *points):
    """Tick after tick, as 0.2.0 documents it."""
    at, *ahead = ([M(x) for x in p] for p in triples(points))
    step, yaw = div(mul(scale, speed), rate), None
    for _ in range(ticks):
        left = step
        while ahead and left.q() > CLOSE:
            way = [sub(b, a) for a, b in zip(at, ahead[0])]
            long = call("hypot", call("hypot", way[0], way[1]), way[2])
            if abs(way[0].q()) > CLOSE or abs(way[2].q()) > CLOSE:
                yaw = call("atan2", sub(0, way[0]), sub(0, way[2]))             # 0 - 0 is +0: half a turn is pi, not -pi
            if long.q() <= left.q() + CLOSE:
                at, left = ahead.pop(0), sub(left, long)
            else:
                at, left = [add(a, mul(w, div(left, long))) for a, w in zip(at, way)], M(0)
    return [*(a.q() for a in at), 0 if yaw is None else 1, Q(0) if yaw is None else yaw.q(), len(ahead)]


@second("editor.snap")
def _(x, spacing):
    """Between the two multiples around it."""
    size, n = abs(x), int(abs(x) / spacing)
    below, above = n * spacing, (n + 1) * spacing
    near = below if size - below < above - size else above
    return [near if x >= 0 else -near]


@second("nav.cell")
def _(x, z, origin_x, origin_z, cell):
    """The cell whose two edges the place lies between, looked for by halving."""
    def find(p, o):
        low, high = -(2 ** 31), 2 ** 31 - 1                       # the answer, if its left edge is not past the place
        while low < high:
            middle = (low + high + 1) // 2
            low, high = (middle, high) if o + middle * cell <= p else (low, middle - 1)
        return low
    return [find(x, origin_x), find(z, origin_z)]


@second("nav.centre")
def _(x, z, origin_x, origin_z, cell):
    """Halfway between the edges."""
    return [((o + n * cell) + (o + (n + 1) * cell)) / 2 for n, o in ((x, origin_x), (z, origin_z))]


@second("nav.length")
def _(*points):
    total, points = M(0), triples(points)
    for a, b in zip(points, points[1:]):
        total = add(total, call("hypot", a[0] - b[0], a[2] - b[2]))
    return [total.q()]


@second("nav.reached")
def _(x, z, to_x, to_z, near):
    """In whole numbers: (near - dx)(near + dx) is the room that is left for dz²."""
    dx, dz = abs(to_x - x), abs(to_z - z)
    return [1 if near >= dx and (near - dx) * (near + dx) >= dz * dz else 0]


@second("creature.drive")
def _(level, rate, ticks, hz, scale):
    """Tick after tick, and never out of its bounds."""
    for _ in range(ticks):
        level = sorted((Q(0), level + rate * scale / hz, Q(1)))[1]
    return [sorted((Q(0), level, Q(1)))[1]]


@second("creature.wander")
def _(x, y, z, first, second_):
    """The point of the circle by the half angle: (1 - t²)/(1 + t²) and 2t/(1 + t²)."""
    first, second_ = first // 2048, second_ // 2048
    far = Q(4 * 2 ** 53 + 8 * second_, 2 ** 53)
    if first == 2 ** 52:
        return [x - far, y, z]
    t = call("tan", mul(circle(), Q(first, 2 ** 53)))
    square = mul(t, t)
    c, s = div(sub(1, square), add(1, square)), div(mul(2, t), add(1, square))
    if first % 2 ** 51 == 0:
        c, s = M(round(float(c))), M(round(float(s)))
    return [add(x, mul(c, far)).q(), y, add(z, mul(s, far)).q()]


def pushed(at, threats):
    """The same sum as lengths and angles: each threat pushes along its angle, by 1 over its distance."""
    east, south = M(0), M(0)
    for t in threats:
        dx, dz = at[0] - t[0], at[2] - t[2]
        far = call("hypot", dx, dz)
        angle = call("atan2", dz, dx)
        by = div(1, far) if dx * dx + dz * dz >= Q(1, 10 ** 6) else mul(far, 10 ** 6)
        east, south = add(east, mul(by, call("cos", angle))), add(south, mul(by, call("sin", angle)))
    return east, south


@second("creature.flee")
def _(*numbers):
    at, *threats = triples(numbers)
    east, south = pushed(at, threats)
    if abs(east.q()) < CLOSE and abs(south.q()) < CLOSE:
        return [*at, 0]
    angle = call("atan2", south, east)
    return [add(at[0], mul(15, call("cos", angle))).q(), at[1], add(at[2], mul(15, call("sin", angle))).q(), 1]


@second("creature.keeps_going")
def _(*numbers):
    """By the cosine itself."""
    at, to, *threats = triples(numbers)
    east, south = pushed(at, threats)
    go = [b - a for a, b in zip(at, to)]
    far = call("hypot", call("hypot", go[0], go[1]), go[2])
    if far.q() <= 5 + CLOSE or abs(east.q()) < CLOSE and abs(south.q()) < CLOSE:
        return [0]
    along = div(add(mul(go[0], east), mul(go[2], south)), mul(far, call("hypot", east, south)))
    return [1 if along.q() > Q(7, 10) + CLOSE else 0]


@second("feelings.grow")
def _(strength, rate, scale):
    """So much in each second, and the seconds of a tick."""
    return [max(Q(-1), min(Q(1), (strength * 60) * (scale / rate)))]


@second("feelings.threat")
def _(x, y, z, radius, strength, rate, scale, *threats):
    """With the distances by MPFR's hypot."""
    near = M(0)
    for p in triples(threats):
        far = call("hypot", call("hypot", p[0] - x, p[1] - y), p[2] - z)
        if sub(far, radius).q() < 0:
            near = add(near, div(sub(radius, far), radius))
    return [max(Q(-1), min(Q(1), mul(near, (strength * 60) * (scale / rate)).q()))]


@second("feelings.caught")
def _(mood, rate, scale, *others):
    """In quarters: with a full affinity four others make one."""
    quarters = Q(0)
    while others:
        (a, b), others = others[:2], others[2:]
        quarters += a * b
    quarters = max(Q(-4), min(Q(4), quarters))
    if float(abs(quarters) / 4) <= 0.01:
        return [mood]
    return [max(Q(-1), min(Q(1), mood + quarters * 15 * scale / rate))]


@second("feelings.fade")
def _(mood, baseline, half_life, ticks, rate, scale):
    """What is left of the mood, and what of the baseline has come."""
    left = call("exp", mul(call("log", 2), -ticks * scale / (rate * half_life)))
    return [add(mul(mood, left), mul(baseline, sub(1, left))).q()]


def turns(pitch, yaw, roll):
    """Hamilton's product of three turns, each about one axis."""
    def about(axis, angle):
        q = [M(0)] * 3 + [call("cos", angle / 2)]
        q[axis] = call("sin", angle / 2)
        return q

    def times(a, b):
        out = []
        for signs in (((3, 0, 1), (0, 3, 1), (1, 2, 1), (2, 1, -1)), ((3, 1, 1), (1, 3, 1), (2, 0, 1), (0, 2, -1)),
                      ((3, 2, 1), (2, 3, 1), (0, 1, 1), (1, 0, -1)), ((3, 3, 1), (0, 0, -1), (1, 1, -1), (2, 2, -1))):
            total = M(0)
            for i, j, s in signs:
                total = add(total, mul(s, mul(a[i], b[j])))
            out.append(total)
        return out
    return [x.q() for x in times(times(about(1, yaw), about(0, pitch)), about(2, roll))]


SECOND["body.rotation"] = SECOND["engine.rotation"] = turns


@second("body.euler")
def _(x, y, z, w):
    """Straight from the quaternion of length 1."""
    n = call("sqrt", x * x + y * y + z * z + w * w)
    x, y, z, w = (div(v, n) for v in (x, y, z, w))
    lift = mul(2, sub(mul(w, x), mul(y, z)))                                            # the sine of the pitch
    twice = lambda a, b, c, d, s: mul(2, add(mul(a, b), mul(s, mul(c, d))))
    less_ = lambda a, b: sub(1, mul(2, add(mul(a, a), mul(b, b))))
    if abs(lift.q()) > 1 - CLOSE:
        return [mul(circle(), Q(1 if lift.q() > 0 else -1, 2)).q(), call("atan2", twice(w, y, x, z, -1), less_(y, z)).q(), Q(0)]
    return [call("asin", lift).q(), call("atan2", twice(x, z, w, y, 1), less_(x, y)).q(), call("atan2", twice(x, y, w, z, 1), less_(x, z)).q()]


@second("body.steps")
def _(ticks, rate, scale, step):
    """Tick after tick, with what is left taken along."""
    done, left = 0, Q(0)
    for _ in range(ticks):
        left += scale / rate
        fit = left // step
        done, left = done + fit, left - fit * step
    return [done]


@second("engine.nested")
def _(*places):
    """math.fsum adds floats and rounds once. Here the sum itself is wanted, so whole numbers over one denominator."""
    d = math.lcm(*(p.denominator for p in places))
    whole = [p.numerator * (d // p.denominator) for p in places]
    return [Q(sum(whole[k::3]), d) for k in range(3)]
