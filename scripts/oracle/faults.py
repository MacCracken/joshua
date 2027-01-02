#!/usr/bin/env python3
"""Plants faults in the oracle, one after the other, and sees whether cross.py notices each, by the reference that has the fault. A check that
cannot fail is none. Works on copies in build/oracle-faults, which it deletes."""
import concurrent.futures, os, shutil, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
COPIES = os.path.join(HERE, "..", "..", "build", "oracle-faults")

# The reference that has to disagree, what is wrong, the file, and what is put in place of what.
FAULTS = [
    ("rng.draw", "another shift", "refs.py", "x ^= x >> 7", "x ^= x >> 9"),
    ("rng.draw", "streams that are numbered from 1", "second.py", "-stream % 2 ** 64", "-1 - stream % 2 ** 64"),
    ("rng.f64", "a 1 that can be drawn", "refs.py", "[Q(step(state) >> 11, 1 << 53)]", "[Q(step(state) >> 11, (1 << 53) - 1)]"),
    ("sim.dt", "seconds for a minute", "refs.py", "[scale / rate]", "[scale / rate * 60]"),
    ("engine.rotation", "pitch and yaw the other way round", "refs.py", '"4f")\ndef _(pitch, yaw, roll):', '"4f")\ndef _(yaw, pitch, roll):'),
    ("rng.f32", "a draw that is rounded to 24 digits and not cut", "refs.py", "Q(draw >> 40, 1 << 24)", "Q(draw + (1 << 39) >> 40, 1 << 24)"),
    ("rng.range", "a draw that can reach the upper end", "refs.py", "(high - low) * Q(draw >> 12, 1 << 52), int", "(high - low) * Q(draw >> 12, (1 << 52) - 1), int"),
    ("rng.normal", "a logarithm without its 2", "refs.py", "near(-2 * near(ln(s)) / s)", "near(-1 * near(ln(s)) / s)"),
    ("ids.entity", "a UUID of version 5", "refs.py", "| 0x4000, low", "| 0x5000, low"),
    ("ids.npc", "an ID that is also one of an entity", "refs.py", "seeded(seed ^ M64, index)", "seeded(seed, index)"),
    ("sim.time", "a tick too few", "second.py", "mul(ticks % rate, scale)", "mul((ticks - 1) % rate, scale)"),
    ("world.distance", "the third axis left out", "refs.py", "zip(p[:3], p[3:])", "zip(p[:2], p[3:])"),
    ("world.within", "somebody exactly at the edge", "refs.py", "zip(a[:3], a[3:6])) <= a[6] ** 2", "zip(a[:3], a[3:6])) < a[6] ** 2"),
    ("world.within", "a negative radius that reaches as far", "refs.py", "int(a[6] >= 0 and sum", "int(sum"),
    ("text.tenths", "a half to the larger one", "refs.py", "[round(x * 10)]", "[(x * 10 + Q(1, 2)).__floor__()]"),
    ("npc.walk", "who arrives just now has not arrived", "refs.py", "if less(left, long):", "if not less(long, left):"),
    ("npc.walk", "who walks backwards", "second.py", "sub(0, way[0]), sub(0, way[2])", "way[0], way[2]"),
    ("editor.snap", "a half to the even one", "refs.py", "steps.__floor__() * spacing", "round(abs(x) / spacing) * spacing"),
    ("nav.cell", "a place left of the grid that is cut and not rounded down", "refs.py", "((p - o) / cell).__floor__()", "int((p - o) / cell)"),
    ("nav.centre", "the corner and not the middle", "refs.py", "(n + Q(1, 2)) * cell", "n * cell"),
    ("nav.length", "a length that goes up and down as well", "second.py", 'call("hypot", a[0] - b[0], a[2] - b[2])', 'call("hypot", call("hypot", a[0] - b[0], a[2] - b[2]), a[1] - b[1])'),
    ("nav.reached", "a waypoint exactly as near as is asked", "refs.py", "(z - to_z) ** 2 <= near ** 2", "(z - to_z) ** 2 < near ** 2"),
    ("creature.drive", "a drive that goes past 1", "refs.py", "min(Q(1), level + rate", "min(Q(2), level + rate"),
    ("creature.wander", "a place up to 13 units away", "refs.py", "4 + 8 * Q(second", "4 + 9 * Q(second"),
    ("creature.flee", "threats that push alike from near and far", "refs.py", "east + dx / square, south + dz / square", "east + dx, south + dz"),
    ("creature.keeps_going", "a way of exactly 5 units", "refs.py", "way is None or square <= 25", "way is None or square < 25"),
    ("creature.keeps_going", "an angle that is a little too narrow", "refs.py", "Q(49, 100) * square", "Q(64, 100) * square"),
    ("feelings.threat", "a threat that is felt from too far away", "refs.py", "if square < radius ** 2:", "if square < 2 * radius ** 2:"),
    ("feelings.caught", "a mood that is caught by the tick", "refs.py", "return [cut(mood + cut(sum_) * 60 * scale / rate)]", "return [cut(mood + cut(sum_))]"),
    ("feelings.caught", "a sum that has no end", "second.py", "quarters = max(Q(-4), min(Q(4), quarters))", "quarters = quarters"),
    ("nav.cell", "a cell that is its f64 and not what is written", "refs.py", '"w": written', '"w": F64.value'),
    ("editor.snap", "a grid that is its f64 and not what is written", "refs.py", '"w": written', '"w": F64.value'),
    ("body.steps", "a step that is its f64 and not what is written", "refs.py", '"w": written', '"w": F64.value'),
    ("world.within", "a radius that is its f64 and not what is written", "refs.py", '"w": written', '"w": F64.value'),
    ("feelings.grow", "a feeling that grows by the tick", "refs.py", "return [cut(strength * 60 * scale / rate)]", "return [strength]"),
    ("rng.f64", "a state of 0 that stays 0", "refs.py", "x = x or 1\n", "x = x\n"),
    ("feelings.fade", "a half-life that is a mean life", "second.py", 'mul(call("log", 2), -ticks', "mul(1, -ticks"),
    ("body.rotation", "the roll after the yaw", "second.py", "times(times(about(1, yaw), about(0, pitch)), about(2, roll))", "times(about(2, roll), times(about(1, yaw), about(0, pitch)))"),
    ("body.euler", "a pitch of the wrong sign", "refs.py", "pitch = atan2(-back[1]", "pitch = atan2(back[1]"),
    ("body.euler", "a body that stands straight up", "refs.py", "atan2(-right[1], right[0]), Q(0)]", "Q(0), Q(0)]"),
    ("body.steps", "a step that is due exactly now", "second.py", "fit = left // step", "fit = -(-left // step) - 1 if left else 0"),
    ("engine.nested", "the last place alone", "refs.py", "for p in triples(places)) for k", "for p in triples(places)[-1:]) for k"),
    ("setting.written", "a number that keeps its zeros", "refs.py", "Decimal(repr(float(x))).normalize()", "Decimal(repr(float(x)))"),
    ("setting.written", "the nearer decimal alone, beside a power of two", "second.py", "abs(d * Q(10) ** power - Q(x)), d % 2)):", "abs(d * Q(10) ** power - Q(x)), d % 2))[:1]:"),
    ("creature.wander", "a cosine that is off by 2^-90", "exact.py", "def cos(x):\n", "def cos(x):\n    return _cos(x) + Fraction(1, 1 << 90)\n\n\ndef _cos(x):\n"),
]


def plant(job):
    k, (name, what, file, old, new) = job
    where = os.path.join(COPIES, str(k))
    shutil.copytree(HERE, where, ignore=shutil.ignore_patterns("__pycache__"))
    with open(os.path.join(where, file)) as f:
        text = f.read()
    if text.count(old) < 1:
        return name, what, f"{file} has no {old!r}"
    with open(os.path.join(where, file), "w") as f:
        f.write(text.replace(old, new, 1))
    r = subprocess.run([sys.executable, "-B", os.path.join(where, "cross.py"), "12", name], capture_output=True, text=True)
    return name, what, None if r.returncode == 1 and r.stdout.startswith(name + "(") else (r.stdout + r.stderr)[-400:] or "nothing was said"


def main():
    shutil.rmtree(COPIES, ignore_errors=True)
    missed = 0
    with concurrent.futures.ThreadPoolExecutor(int(os.environ.get("JOBS", 4))) as pool:
        for name, what, wrong in pool.map(plant, enumerate(FAULTS)):
            missed += wrong is not None
            print(f"{'caught' if wrong is None else 'MISSED'}  {name}: {what}" + (f"\n        {wrong}" if wrong else ""))
    shutil.rmtree(COPIES, ignore_errors=True)
    names = {f[0] for f in FAULTS}
    sys.path.insert(0, HERE)
    from refs import REFS
    print(f"{len(FAULTS)} faults in {len(names)} of {len(REFS)} references, {missed} missed")
    sys.exit(missed > 0)


if __name__ == "__main__":
    main()
