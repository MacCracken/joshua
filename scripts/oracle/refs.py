"""The references: what the functions of joshua compute, written from their documentation and from cited sources in exact arithmetic
(exact.py). Never from the order in which Rust computes, and never from the port.

REFS has one entry for each: the items of 0.2.0 whose right values it has, the kinds of its arguments and results, and the function that
works out the exact results. A kind is f (f32), d (f64), w (a setting: an f64 that stands for the decimal that is written), i (a whole
number, or a decision as 1 or 0) or s (a decimal as its source prints it); a digit in front repeats it, and a star behind takes all that is
left. Numbers go in as their bits and come out as fractions or Reals.

A setting is the shortest decimal that names its f64 (0003, decided by the maintainer on 2027-01-01): a cell of 0.1 is one of 1/10.

second.py has the same functions by another way, and cross.py holds the two against each other.

    scripts/oracle/refs.py                            lists the references
    scripts/oracle/refs.py sim.time 3 20 1            prints one's results for these arguments, as they are stored
    scripts/oracle/refs.py rng.f32 4294967295         an f32 or f64 may be given as its bits as well, 0x3f800000
"""
import collections, re, sys
from decimal import Decimal
from fractions import Fraction as Q

from exact import F32, F64, _exactly, atan2, cos, less, ln, pi, power, sin, sqrt, whole

Ref = collections.namedtuple("Ref", "name rust args out work")
REFS = {}
M64 = (1 << 64) - 1


def ref(name, rust, args, out):
    """Keeps a reference. `rust` is "file: name, name; file: name", or nothing for what only the port has."""
    items = [(f"src/{part.split(': ')[0]}", n) for part in rust.split("; ") if part for n in part.split(": ")[1].split(", ")]

    def keep(work):
        REFS[name] = Ref(name, items, args, out, work)
        return work
    return keep


def kinds(text, count):
    """The kinds of `count` arguments, one letter each: "3fd*" with 6 is fffddd. A star repeats what stands before it: "i3d*" has
    whole triples."""
    out, rest = "", None
    for n, k, star in re.findall(r"(\d*)([fdwis])(\*?)", text):
        if star:
            rest = (int(n) if n else 1) * k
        else:
            out += k * (int(n) if n else 1)
    while rest and len(out) < count:
        out += rest
    assert len(out) == count, (text, count)
    return out


def written(bits):
    """The decimal that an f64 stands for in a setting. Python writes the shortest one that is read back as the same number."""
    return Q(repr(float(F64.value(bits))))


def results(name, bits):
    """The exact results of a reference for arguments given as bits."""
    r = REFS[name]
    return r.work(*({"f": F32.value, "d": F64.value, "w": written, "i": int, "s": Q}[k](b) for k, b in zip(kinds(r.args, len(bits)), bits)))


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def triples(numbers):
    return [numbers[i:i + 3] for i in range(0, len(numbers), 3)]


def turned(part):
    """(cosine, sine) of a part of a whole turn. Exact numbers at its quarters."""
    quarters = 4 * part
    if _exactly(quarters) and quarters.denominator == 1:
        return [(Q(1), Q(0)), (Q(0), Q(1)), (Q(-1), Q(0)), (Q(0), Q(-1))][int(quarters) % 4]
    return cos(2 * pi * part), sin(2 * pi * part)


# ── random numbers and IDs: src/rng.rs, src/world.rs ─────────────────────────────────────────────────────────────────────────

def mix(z):
    """An output of SplitMix64: G. Steele, D. Lea and C. Flood, Fast Splittable Pseudorandom Number Generators, OOPSLA 2014."""
    z = (z + 0x9E3779B97F4A7C15) & M64
    z = (z ^ z >> 30) * 0xBF58476D1CE4E5B9 & M64
    z = (z ^ z >> 27) * 0x94D049BB133111EB & M64
    return z ^ z >> 31


def step(x):
    """The next state of xorshift64, which is the draw as well: G. Marsaglia, Xorshift RNGs, J. Stat. Soft. 8(14), 2003, with the shifts 13, 7
    and 17. A state of 0 counts as 1 (tyche's docs/api.md)."""
    x = x or 1
    x ^= x << 13 & M64
    x ^= x >> 7
    return x ^ x << 17 & M64


@ref("rng.draw", "rng.rs: SimRng, SimRng::new, SimRng::next_u32; simulation.rs: Simulation::rand_u32, Simulation::reseed_rng", "3i", "2i")
def _(seed, stream, nth):
    """The nth number, counted from 1, and the state after it: the upper half of the draw of a stream of tyche's (its ADR 0002), which begins
    at an output of SplitMix64. joshua's stream n is tyche's number -1 - n."""
    state = mix(mix(seed) + (M64 - stream) * 0x9E3779B97F4A7C15 & M64) or 1
    for _ in range(nth):
        state = step(state)
    return [state >> 32, state]


@ref("rng.f64", "rng.rs: SimRng::next_f64; simulation.rs: Simulation::rand_f64", "i", "d")
def _(state):
    """In [0, 1): the upper 53 bits of the next draw, in 2^53 equal parts."""
    return [Q(step(state) >> 11, 1 << 53)]


@ref("rng.f32", "rng.rs: SimRng::next_f32", "i", "f")
def _(draw):
    """In [0, 1): the upper 24 bits of the draw, which an f32 can hold."""
    return [Q(draw >> 40, 1 << 24)]


@ref("rng.range", "rng.rs: SimRng::next_f64_range; simulation.rs: Simulation::rand_range", "2di", "di")
def _(low, high, draw):
    """In [low, high), and whether it is below the upper end: where the nearest number is the end itself, the one below it is right (C3)."""
    return [low + (high - low) * Q(draw >> 12, 1 << 52), int(low < high)]


@ref("rng.normal", "rng.rs: SimRng::next_normal", "i", "di")
def _(state):
    """N(0, 1) from the state before it, and the state after: G. Marsaglia and T. Bray, A Convenient Method for Generating Normal Variables,
    SIAM Review 6(3), 1964. tyche defines the number as v·√(-2 ln s / s) in binary64, each operation rounded (docs/api.md), so the rounding is
    part of it. Its logarithm is the nearest f64 but for one draw in ten million, which is the next one to it."""
    near = lambda x: F64.value(F64.nearest(x))
    while True:
        point = []
        for _ in range(2):
            state = step(state)
            point.append(Q(state >> 11, 1 << 52) - 1)
        s = near(near(point[0] ** 2) + near(point[1] ** 2))
        if 0 < s < 1:
            return [near(point[0] * near(sqrt(near(-2 * near(ln(s)) / s)))), state]


def seeded(seed, index):
    """The two halves of a version 4 UUID (RFC 9562, 5.4) made of a seed and an index. The mixing is an output of SplitMix64."""
    high = mix(seed)
    low = index ^ mix(high) >> 2
    return [high & ~0xF000 | 0x4000, low & M64 >> 2 | 1 << 63]


@ref("ids.entity", "world.rs: EntityId::from_seed; simulation.rs: Simulation::next_entity_id", "2i", "2i")
def _(seed, index):
    return seeded(seed, index)


@ref("ids.npc", "npc.rs: NpcId::from_seed", "2i", "2i")
def _(seed, index):
    """With every bit of the seed the other way round, so that it is not also the ID of an entity."""
    return seeded(seed ^ M64, index)


# ── settings ─────────────────────────────────────────────────────────────────────────────────────────────────────────────────

@ref("setting.written", "", "d", "2i")
def _(x):
    """The decimal that an f64 stands for in a setting, as a whole number that doesn't end with a 0, and the power of ten that belongs to it. 0
    has a power of 0."""
    sign, digits, power = Decimal(repr(float(x))).normalize().as_tuple()
    whole_ = int("".join(map(str, digits)))
    return [-whole_ if sign else whole_, power if whole_ else 0]


# ── time: src/simulation.rs ─────────────────────────────────────────────────────────────────────────────────────────────────

@ref("sim.dt", "simulation.rs: SimulationConfig::dt", "iw", "d")
def _(rate, scale):
    """Seconds for each tick."""
    return [scale / rate]


@ref("sim.time", "simulation.rs: Simulation::sim_time, Simulation::step", "2iw", "d")
def _(ticks, rate, scale):
    """The number of ticks times the exact length of one, and not times its f64."""
    return [ticks * scale / rate]


# ── places: src/world.rs, src/npc.rs ────────────────────────────────────────────────────────────────────────────────────────

@ref("world.distance", "world.rs: Entity::distance_to; npc.rs: Npc::perceive", "6d", "d")
def _(*p):
    return [sqrt(sum((a - b) ** 2 for a, b in zip(p[:3], p[3:])))]


@ref("world.within", "world.rs: World::query_radius, World::query_radius_indexed; simulation.rs: Simulation::tick_npcs", "6dw", "i")
def _(*a):
    """Whether a place is within a radius of a centre: for seeing, for hearing and for moods alike (C19). Exactly at the edge counts, and a
    negative radius reaches nothing."""
    return [int(a[6] >= 0 and sum((x - y) ** 2 for x, y in zip(a[:3], a[3:6])) <= a[6] ** 2)]


@ref("text.tenths", "npc.rs: Npc::tick", "d", "i")
def _(x):
    """How many tenths stand in a text with one digit behind the point, as memories have them: the nearest, and the even one of two."""
    return [round(x * 10)]


@ref("npc.walk", "npc.rs: Npc::walk; simulation.rs: Simulation::tick_npcs, Simulation::tick_npcs_on", "2i2w3d3d*", "3didi")
def _(ticks, rate, scale, speed, *points):
    """Where somebody is who has walked for some ticks along points, no two of which that follow each other are the same: the place;
    whether they have turned, and their yaw, 0 towards -Z, above -pi and up to pi; and how many points are left. A point is reached when the way so far is long
    enough, exactly so included."""
    left = ticks * scale * speed / rate
    at, *ahead = triples(points)
    yaw = None
    while ahead and less(0, left):
        way = [b - a for a, b in zip(at, ahead[0])]
        long = sqrt(dot(way, way))
        if way[0] or way[2]:
            yaw = atan2(-way[0], -way[2])
        if less(left, long):
            at = [a + w * left / long for a, w in zip(at, way)]
            break
        at, left = ahead.pop(0), left - long
    return [*at, int(yaw is not None), yaw if yaw is not None else Q(0), len(ahead)]


# ── the editor: src/editor.rs ───────────────────────────────────────────────────────────────────────────────────────────────

@ref("editor.snap", "editor.rs: EditorState::snap", "dw", "d")
def _(x, spacing):
    """The nearest multiple of the spacing, and of two alike the one farther from 0."""
    steps = abs(x) / spacing + Q(1, 2)
    return [steps.__floor__() * spacing * (-1 if x < 0 else 1)]


# ── finding ways: src/navigation.rs ─────────────────────────────────────────────────────────────────────────────────────────

@ref("nav.cell", "navigation.rs: Navigator::world_to_grid", "4dw", "2i")
def _(x, z, origin_x, origin_z, cell):
    """The cell in which a place is. What is too far out for a whole number of 32 bits is at its end."""
    return [max(-1 << 31, min((1 << 31) - 1, ((p - o) / cell).__floor__())) for p, o in ((x, origin_x), (z, origin_z))]


@ref("nav.centre", "navigation.rs: Navigator::grid_to_world", "2i2dw", "2d")
def _(x, z, origin_x, origin_z, cell):
    return [o + (n + Q(1, 2)) * cell for n, o in ((x, origin_x), (z, origin_z))]


@ref("nav.length", "navigation.rs: NavPath::new", "3d*", "d")
def _(*points):
    """Measured in the plane of X and Z."""
    points = triples(points)
    return [sum((sqrt((b[0] - a[0]) ** 2 + (b[2] - a[2]) ** 2) for a, b in zip(points, points[1:])), Q(0))]


@ref("nav.reached", "navigation.rs: Navigator::step_path", "4dw", "i")
def _(x, z, to_x, to_z, near):
    """Whether a waypoint is as near as is asked for, in the plane of X and Z."""
    return [int(near >= 0 and (x - to_x) ** 2 + (z - to_z) ** 2 <= near ** 2)]


# ── creatures: src/creature.rs ──────────────────────────────────────────────────────────────────────────────────────────────

@ref("creature.drive", "creature.rs: CreatureState::drive, CreatureState::set_drive, CreatureState::tick, CreatureState::act", "fs2iw", "f")
def _(level, rate, ticks, hz, scale):
    """A drive that changes at a rate for each second, after some ticks. It stays between 0 and 1."""
    return [max(Q(0), min(Q(1), level + rate * ticks * scale / hz))]


@ref("creature.wander", "creature.rs: CreatureState::act", "3d2i", "3d")
def _(x, y, z, first, second):
    """A place somewhere around: in a direction from the first draw, 4 to 12 units away by the second. The draws are words of tyche's, and the
    upper 53 bits of each count, as for rng.f64."""
    c, s = turned(Q(first >> 11, 1 << 53))
    far = 4 + 8 * Q(second >> 11, 1 << 53)
    return [x + c * far, y, z + s * far]


def away_from(at, threats):
    """The sum of the ways away from threats in the plane, each by 1 over its length, and at most by a thousand. None where it is none."""
    east, south = Q(0), Q(0)
    for t in threats:
        dx, dz = at[0] - t[0], at[2] - t[2]
        square = max(dx * dx + dz * dz, Q(1, 10 ** 6))
        east, south = east + dx / square, south + dz / square
    return (east, south, sqrt(east ** 2 + south ** 2)) if east or south else None


@ref("creature.flee", "creature.rs: CreatureState::act", "3d3d*", "3di")
def _(*numbers):
    """15 units away from threats, more from those that are near; and whether there is such a way. Without one it stays here: 0.2.0 takes any
    direction then, which is creature.wander's affair."""
    at, *threats = triples(numbers)
    way = away_from(at, threats)
    if way is None:
        return [*at, 0]
    return [at[0] + 15 * way[0] / way[2], at[1], at[2] + 15 * way[1] / way[2], 1]


@ref("creature.keeps_going", "creature.rs: CreatureState::act", "6d3d*", "i")
def _(*numbers):
    """Whether who flees goes on to where they were going: it is more than 5 units away, and less than some 45 degrees off, a cosine above
    0.7."""
    at, to, *threats = triples(numbers)
    way = away_from(at, threats)
    go = [b - a for a, b in zip(at, to)]
    square = dot(go, go)
    if way is None or square <= 25:
        return [0]
    along = go[0] * way[0] + go[2] * way[1]                                # = cosine · |go| · |way|
    return [int(along > 0 and along ** 2 > Q(49, 100) * square * (way[0] ** 2 + way[1] ** 2))]


# ── feelings: src/npc.rs ────────────────────────────────────────────────────────────────────────────────────────────────────

def cut(x):
    """A mood is from -1 to 1."""
    return Q(1) if less(1, x) else Q(-1) if less(x, -1) else x


@ref("feelings.grow", "npc.rs: Npc::mood", "siw", "d")
def _(strength, rate, scale):
    """What a feeling has become after a tick in which somebody is in sight, from 0. The strength is that of a tick at 60 Hz, and it grows by
    time (C14)."""
    return [cut(strength * 60 * scale / rate)]


@ref("feelings.threat", "npc.rs: Npc::mood", "3dwsiw3d*", "d")
def _(x, y, z, radius, strength, rate, scale, *threats):
    """The same for all threats in sight together: each is as strong as that right here, and nothing at the edge of what is seen."""
    near = Q(0)
    for p in triples(threats):
        square = sum((a - b) ** 2 for a, b in zip((x, y, z), p))
        if square < radius ** 2:
            near = near + (1 - sqrt(square) / radius)
    return [cut(near * strength * 60 * scale / rate)]


@ref("feelings.caught", "npc.rs: apply_mood_contagion", "diw2d*", "d")
def _(mood, rate, scale, *others):
    """What a feeling has become after a tick of contagion. Of each of the others, who feel `a` and for whom the affinity is `b`, it catches
    a b / 4: bhava's rule with an expressiveness and a susceptibility of one half. The sum is at most 1, is felt from 0.01 on, and is that of a
    tick at 60 Hz (C36, C38)."""
    sum_ = sum((a * b / 4 for a, b in zip(others[::2], others[1::2])), Q(0))
    if F64.value(F64.nearest(abs(sum_))) <= F64.value(F64.nearest(Q(1, 100))):
        return [mood]
    return [cut(mood + cut(sum_) * 60 * scale / rate)]


@ref("feelings.fade", "npc.rs: Npc::with_decay_half_life", "2dw2iw", "d")
def _(mood, baseline, half_life, ticks, rate, scale):
    """A mood that goes back to its baseline, half of the way in each half-life (C11)."""
    return [baseline + (mood - baseline) * power(Q(2), -ticks * scale / rate / half_life)]


# ── bodies: src/physics.rs, src/engine.rs ────────────────────────────────────────────────────────────────────

def quaternion(pitch, yaw, roll):
    """First the roll about Z, then the pitch about X, then the yaw about Y: x, y, z, w."""
    (cp, sp), (cy, sy), (cr, sr) = ((cos(a / 2), sin(a / 2)) for a in (pitch, yaw, roll))
    return [cy * sp * cr + sy * cp * sr, sy * cp * cr - cy * sp * sr, cy * cp * sr - sy * sp * cr, cy * cp * cr + sy * sp * sr]


@ref("body.rotation", "physics.rs: PhysicsBridge::add_body", "3d", "4d")
def _(pitch, yaw, roll):
    return quaternion(pitch, yaw, roll)


@ref("body.euler", "physics.rs: PhysicsBridge::sync_to_world", "4d", "3d")
def _(x, y, z, w):
    """Pitch, yaw and roll of a quaternion of any length but 0. Straight up or down yaw and roll turn about the same axis: then it is all
    yaw."""
    n = x * x + y * y + z * z + w * w
    back = [2 * (x * z + w * y) / n, 2 * (y * z - w * x) / n, 1 - 2 * (x * x + y * y) / n]          # where the axis Z goes
    pitch = atan2(-back[1], sqrt(1 - back[1] ** 2)) if abs(back[1]) != 1 else pi * Q(1, 2) * (1 if back[1] < 0 else -1)
    if abs(back[1]) == 1:
        right = [1 - 2 * (y * y + z * z) / n, 2 * (x * z - w * y) / n]                               # the axis X, its x and z
        return [pitch, atan2(-right[1], right[0]), Q(0)]
    return [pitch, atan2(back[0], back[2]), atan2(2 * (x * y + w * z), w * w - x * x + y * y - z * z)]


@ref("body.steps", "physics.rs: PhysicsBridge::step; simulation.rs: Simulation::step_physics", "2i2w", "i")
def _(ticks, rate, scale, step):
    """How many steps of physics fit into some ticks, for a game that asks for steps of a length of their own. What is left counts for the
    next ones. Without such a length there is one step for each tick (C9)."""
    return [(ticks * scale / rate / step).__floor__()]


@ref("engine.rotation", "engine.rs: KiranBridge::sync_world", "3d", "4f")
def _(pitch, yaw, roll):
    return quaternion(pitch, yaw, roll)


@ref("engine.nested", "engine.rs: from_kiran_scene", "3f*", "3d")
def _(*places):
    """Where the last of some entities is, each of which hangs on the one before."""
    return [sum(p[k] for p in triples(places)) for k in range(3)]


def main():
    if len(sys.argv) < 2:
        for r in REFS.values():
            print(f"{r.name:24}({r.args}) -> {r.out:8}{', '.join(f'{f}: {n}' for f, n in r.rust)}")
        return
    name, words = sys.argv[1], sys.argv[2:]
    r = REFS[name]
    bits = [w if k == "s" else int(w, 0) if k == "i" or w.startswith("0x") else (F32 if k == "f" else F64).text(w) for k, w in zip(kinds(r.args, len(words)), words)]
    out = results(name, bits)
    for k, x in zip(kinds(r.out, len(out)), out):
        print(x if k == "i" else (F32 if k == "f" else F64).show((F32 if k == "f" else F64).nearest(x)))


if __name__ == "__main__":
    main()
