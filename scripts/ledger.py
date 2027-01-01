#!/usr/bin/env python3
"""The ledger of the port: every test, public item and bench of joshua 0.2.0, with the phase that ports it and where that was done.

    scripts/ledger.py                 writes docs/development/ledger.md
    scripts/ledger.py --check         the gate: the ledger is current, and nothing is missing that is due
    scripts/ledger.py --open 2.1      what a phase still has to port

It reads rust-old/ as text. A comment in the Cyrius source says what a function ports, by the names that --open prints:

    # rust src/world.rs: despawn_removes_entity, doc 12               in tests/**/*.tcyr, for tests and `doc <line>`
    # rust src/world.rs: World::spawn, World::despawn                 in src/*.cyr, for public items
    # rust benches/benchmarks.rs: world_spawn_100                     in tests/**/*.bcyr

A phase is due once the plan ticks it. Errors are: something due that is not ported and not in DROPPED, a comment that names nothing of
0.2.0, one over a test that never runs, an entry of DROPPED or a rule of PHASES that matches nothing, a function that gives a number and
has neither a reference in the oracle nor a reason in PLAIN, and a ledger that is not current. A type stands for its fields or variants,
`T::json` for reading and writing it as JSON, `T::default` for its default and `T::display` for its text. What 0.2.0 only passes on from
another crate is not listed: whoever needs it takes it from that library. It comes from kiran's (1d1a638).
"""
import collections, glob, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LEDGER, PLAN = "docs/development/ledger.md", "docs/development/joshua-port-plan.md"
VIDEO = "Video comes after 1.0.0 (D1). It gets phases of its own then"
DROPPED = {
    ("src/creature.rs", "CreatureState::instinct_action"): "Deprecated in 0.2.0: `act` does what it was meant to do (0002, row 12)",
    ("src/creature.rs", "creature_instinct_action"): "Deprecated in 0.2.0: `act` does what it was meant to do (0002, row 12)",
    ("src/world.rs", "world_reads_the_format_of_0_1_0"): "Files of the Rust versions are not promised to load (D12, and 0002, row 9)",
    ("src/simulation.rs", "simulation_reads_the_format_of_0_1_0"): "Files of the Rust versions are not promised to load (D12, and 0002, row 9)",
    ("benches/integrations.rs", "video_frame_720p"): VIDEO,
}
LATER = ("src/media.rs", "src/media/")                                  # all of it is for after 1.0.0

# (file, what the name begins with or matches, phase): the first rule that fits.
PHASES = [
    # What M1 makes for everybody, and what is saved of it once JSON is there
    ("src/rng.rs", r"\w+::json|serde_", "1.2"), ("src/world.rs", r"EntityId::json|entity_id_serde", "1.2"), ("src/npc.rs", r"NpcId::json|npc_id_serde", "1.2"),
    ("tests/integration.rs", r"npc_id_roundtrip", "1.2"),
    ("src/error.rs", r"", "1.1"), ("src/rng.rs", r"", "1.1"), ("src/logging.rs", r"", "1.1"), ("src/blocking.rs", r"", "8.3"),
    ("src/world.rs", r"EntityId|entity_ids?_", "1.1"), ("src/npc.rs", r"NpcId|npc_id_|npc_and_entity_ids", "1.1"),
    ("src/world.rs", r"", "2.1"),
    ("src/simulation.rs", r"Simulation::tick_npcs", "4.1"), ("src/simulation.rs", r"Simulation::load_scene|load_scene|scene_", "4.2"),
    ("src/simulation.rs", r"Simulation::step_physics", "7.1"), ("src/simulation.rs", r"", "3.1"),
    ("src/replay.rs", r"", "3.2"),
    ("src/npc.rs", r"NpcAction|npc_action_", "3.1"),                                # the events of a tick have one inside
    ("src/npc.rs", r"Npc::(with_emotional|with_decay|apply_mood|stimulate|mood|record_interaction|relationship_to|allies|rivals)|apply_mood_contagion", "6.1"),
    ("src/npc.rs", r"npc_(emotional|relationships|stimulate|has_emotional|apply_mood|tick_with)|mood_|emotions_|extreme_ticks", "6.1"),
    ("src/npc.rs", r"", "4.1"),
    ("src/scene.rs", r"SceneDefinition::to_toml|scene_definition_to_toml", "4.3"),  # waits for a cyrius with bayan 1.11.12 (K12)
    ("src/scene.rs", r"", "4.2"), ("src/lib.rs", r"", "4.2"),
    ("src/editor.rs", r"", "5.1"), ("src/editor/", r"", "5.1"),
    ("src/creature.rs", r"", "6.2"), ("src/navigation.rs", r"", "6.3"),
    ("src/physics.rs", r"PhysicsEvent", "3.1"), ("src/physics.rs", r"", "7.1"), ("src/physics/", r"", "7.1"), ("src/engine.rs", r"", "7.2"),
    ("src/script.rs", r"", "8.1"), ("src/script/runner.rs", r"ScriptRunner::with_interpreter", "8.2"),
    ("src/script/runner/tests.rs", r"lua_|script_does_not_see|nothing_outlives|script_cannot_reach", "8.2"), ("src/script/", r"", "8.1"),
    ("src/npc/ai", r"", "8.3"), ("src/security.rs", r"", "8.4"),
    ("src/multiplayer.rs", r"", "9.1"), ("src/multiplayer/", r"", "9.1"), ("src/audit.rs", r"", "9.2"),
    # Tests of several modules go with the last one they need
    ("tests/integration.rs", r"error_types", "1.1"), ("tests/integration.rs", r"world_", "2.1"),
    ("tests/integration.rs", r"simulation_", "3.1"), ("tests/integration.rs", r"replay_", "3.2"), ("tests/integration.rs", r"npc_", "4.1"),
    ("tests/integration.rs", r"scene_", "4.2"), ("tests/integration.rs", r"editor_", "5.1"), ("tests/integration.rs", r"script_", "8.1"),
    ("tests/integration.rs", r"multiplayer_", "9.1"),
    ("tests/creatures.rs", r"", "6.2"), ("tests/everything.rs", r"", "10.1"), ("tests/determinism.rs", r"", "4.2"),
    ("tests/npcs.rs", r"speed_comes_from_the_scene", "4.2"), ("tests/npcs.rs", r"npc_finds_the_way", "6.3"), ("tests/npcs.rs", r"", "4.1"),
    ("tests/regressions.rs", r"logging_", "1.1"),
    ("tests/regressions.rs", r"world_|indexed_|negative_|properties_", "2.1"),
    ("tests/regressions.rs", r"loaded_|invalid_|zero_max|running_|metrics_", "3.1"),
    ("tests/regressions.rs", r"recording_|frames_", "3.2"), ("tests/regressions.rs", r"memory_|script_starts|first_of", "4.1"),
    ("tests/regressions.rs", r"bad_scene|positions_that", "4.2"), ("tests/regressions.rs", r"emotions_|contagion_", "6.1"),
    ("tests/regressions.rs", r"a_threat|any_drive", "6.2"), ("tests/regressions.rs", r"positions_left|path_ends|nan_is", "6.3"),
    ("tests/regressions.rs", r"remapped_|rotation_|unmoved_|system_|scene_conversion_|tags_reach", "7.2"),
    ("tests/regressions.rs", r"player_|debug_output", "9.1"),
    ("benches/benchmarks.rs", r"world_", "2.1"), ("benches/benchmarks.rs", r"simulation_", "3.1"), ("benches/benchmarks.rs", r"replay_", "3.2"),
    ("benches/benchmarks.rs", r"npc_|tick_100", "4.1"), ("benches/benchmarks.rs", r"scene_", "4.2"), ("benches/benchmarks.rs", r"editor_", "5.1"),
    ("benches/integrations.rs", r"physics_", "7.1"), ("benches/integrations.rs", r"script_", "8.1"), ("benches/integrations.rs", r"audit_", "9.2"),
]
# Functions that give a number and need no reference: nothing in them is rounded, or another library works it out.
PLAIN = {
    "src/world.rs": {"Entity::position_vec": "three numbers as they are"},
    "src/simulation.rs": {"Simulation::rng": "the generator itself"},
    "src/npc.rs": {"Npc::destination": "a point that was given"},
    "src/navigation.rs": {"NavPath::next_waypoint": "a point that was given", "Navigator::cell_size": "a number that was given",
                          "Navigator::find_path": "raasta finds the cells. Their places are `nav.grid_to_world`, the length `nav.length`",
                          "Navigator::route": "the points of `find_path`", "Navigator::find_path_for_npc": "the same, from where the NPC is"},
    "src/physics/impetus_bridge.rs": {"ImpetusBridge::velocity": "impetus's own"},
    "src/npc/ai.rs": {"AiDirector::total_cost_usd": "a sum of whole millionths, as hoosh tells them"},
    "src/security.rs": {"NpcGuard::risk": "t-ron's own"},
}
KINDS = {"test": ".tcyr", "item": ".cyr", "bench": ".bcyr"}
TITLES = {"test": "Tests", "item": "Public items", "bench": "Benches"}
MARK = re.compile(r"^\s*# rust (\S+): (.+)$")
Item = collections.namedtuple("Item", "kind file name phase number")


# ── what 0.2.0 has ───────────────────────────────────────────────────────────────────────────────────────────────────

def phase(file, name, used):
    for i, (where, what, p) in enumerate(PHASES):
        if (file == where if where.endswith(".rs") else file.startswith(where)) and re.match(what, name):
            used.add(i)
            return p
    raise SystemExit(f"ledger.py: no rule of PHASES fits {file}: {name}")


def rust(file):
    with open(os.path.join(ROOT, "rust-old", file)) as f:
        return f.read()


def split(text):
    """The library part of a file, and its tests."""
    m = re.search(r"(?m)^#\[cfg\((?:all\()?test", text)
    return (text[:m.start()], text[m.start():]) if m else (text, "")


def unfolded(text):
    """The text with the insides of its modules moved to the left, so that what is in them looks like what is not."""
    out, inside = [], False
    for line in text.splitlines():
        if re.match(r"(?:pub )?mod \w+ \{$", line):
            inside = True
        elif inside and line == "}":
            inside = False
        else:
            out.append(line[4:] if inside else line)
    return "\n".join(out)


def public(library):
    """(name, the attributes above it, whether it gives a number) of every public item, in order. A method is Type::method."""
    out, inside, trait, above = [], None, None, ""
    lines = unfolded(library).splitlines()
    for n, line in enumerate(lines):
        code = line.strip()
        if code.startswith("#["):
            above += code + "\n"
            continue
        if code.startswith("//") or not code:
            continue
        if re.match(r"^\s+", line) is None and (m := re.match(r"(?:unsafe )?impl(?:<.*?>)?\s+(?:(.+?) for )?(\w+)", code)):
            of = (m[1] or "").split("::")[-1]
            inside = None if m[1] else m[2]
            if of in ("Default", "Display", "Serialize", "FromIterator<Entity>"):
                out.append((f"{m[2]}::" + {"Serialize": "json", "FromIterator<Entity>": "from_iter"}.get(of, of.lower()), above, False))
        elif m := re.match(r"pub (?:const |async |unsafe )*fn (\w+)", code):
            whole = " ".join(lines[n:n + 12]).split("{")[0]
            number = bool(re.search(r"->.*\b(f64|f32|DVec3|GridPos|NavPath|SimRng)\b", whole)) and not whole.rstrip().endswith("-> Self")
            out.append((f"{inside}::{m[1]}" if inside and line[0] == " " else m[1], above, number))
        elif m := re.match(r"pub (struct|enum|trait|type|const) (\w+)", code):
            out.append((f"{inside}::{m[2]}" if inside and line[0] == " " else m[2], above, False))
            trait = m[2] if m[1] == "trait" else trait
            derived = " ".join(re.findall(r"derive\((.*)\)", above))
            out += [(f"{m[2]}::default", above, False)] * ("Default" in derived) + [(f"{m[2]}::json", above, False)] * ("Serialize" in derived)
        elif trait and line[0] == " " and (m := re.match(r"fn (\w+)", code)):
            out.append((f"{trait}::{m[1]}", above, False))
        if line.startswith("}"):
            inside = trait = None
        above = ""
    return list(dict.fromkeys(out))


def documented(text):
    """(line, the name of what comes after it) of every example in the documentation that runs."""
    lines, out, open_ = text.splitlines(), [], False
    for n, line in enumerate(lines, 1):
        if not (m := re.match(r"\s*//[/!] ?```(\S*)", line)):
            continue
        if not open_ and not re.search(r"ignore|text|sh|toml", m[1]):
            name = "" if "//!" in line else next((x[1] for l in lines[n:] if (x := re.match(r"\s*(?:pub )?(?:struct|enum|trait|fn|impl(?:<.*?>)?(?: Default for)?) (\w+)", l))), "")
            out.append((n, name))
        open_ = not open_
    return out


def everything():
    """All items of 0.2.0 that 1.0.0 ports, and how many wait for video."""
    out, used, waiting = [], set(), 0
    files = lambda pattern: sorted(os.path.relpath(p, os.path.join(ROOT, "rust-old")) for p in glob.glob(os.path.join(ROOT, "rust-old", pattern), recursive=True))
    for file in files("src/**/*.rs") + files("tests/*.rs"):
        text = rust(file)
        library, tests = split(text)
        if file.startswith("tests/") or file.endswith("/tests.rs"):
            library, tests = "", text
        found = [("item", n, a, number) for n, a, number in public(library)]
        for above, name in re.findall(r"((?:^[ \t]*#\[[^\n]*\]\n)*)^[ \t]*(?:pub )?(?:async )?fn (\w+)", tests, re.M):
            if re.search(r"#\[(?:tokio::)?test", above):
                found.append(("test", name, above, False))
        found += [("test", f"doc {n}", name, False) for n, name in documented(library)]
        if file.startswith(LATER):
            waiting += len(found)
            continue
        out += [Item(kind, file, n, phase(file, n if not n.startswith("doc ") else a, used), number) for kind, n, a, number in found]
    for file in files("benches/*.rs"):
        for name in re.findall(r'bench_function\(\s*"([^"]+)"', rust(file)):
            if (file, name) in DROPPED:
                out.append(Item("bench", file, name, "", False))
            else:
                out.append(Item("bench", file, name, phase(file, name, used), False))
    unused = [PHASES[i] for i in range(len(PHASES)) if i not in used]
    twice = [k for k, n in collections.Counter((i.kind, i.file, i.name) for i in out).items() if n > 1]
    if unused or twice:
        raise SystemExit(f"ledger.py: rules that fit nothing: {unused}; names that are there twice: {twice}")
    return out, waiting


# ── what the port has ────────────────────────────────────────────────────────────────────────────────────────────────

def never_run(text):
    """The lines of a program that stand over, or in, a function that it never reaches."""
    owner, calls, fn, waiting = [""], collections.defaultdict(set), "", 0
    for line in text.split("\n"):
        starts = re.match(r"fn (\w+)\(", line)
        if starts:
            fn = starts[1]
            owner[len(owner) - waiting:] = [fn] * waiting
        owner.append(fn)
        code = re.sub(r'"(?:[^"\\]|\\.)*"', "", line[starts.end():] if starts else line).split("#")[0]
        calls[fn] |= {a or b for a, b in re.findall(r"\b(\w+)\s*\(|&(\w+)", code)}
        waiting = waiting + 1 if not fn and line.startswith("#") else 0
        if fn and (line == "}" or starts and line.endswith("}")):
            fn = ""
    reached, todo = {""}, list(calls[""])
    while todo:
        name = todo.pop()
        if name in calls and name not in reached:
            reached.add(name)
            todo += calls[name]
    return {n for n, o in enumerate(owner) if o not in reached}


def ported():
    """{(kind, file, name): where}, and what is wrong with the comments that say so."""
    out, wrong = {}, []
    for path in sorted(p for d in ("src", "tests", "programs") for p in glob.glob(os.path.join(ROOT, d, "**", "*.*cyr"), recursive=True)):
        where = os.path.relpath(path, ROOT)
        kind = next((k for k, end in KINDS.items() if where.endswith(end)), None)
        if kind is None:                                                # a fuzzer: 0.2.0 has none to port
            continue
        with open(path) as f:
            text = f.read()
        idle = never_run(text) if kind != "item" else ()
        for n, line in enumerate(text.split("\n"), 1):
            if m := MARK.match(line):
                for name in m[2].split(", "):
                    out.setdefault((kind, m[1], name.strip()), f"{where}:{n}")
                if n in idle:
                    wrong.append(f"{where}:{n} stands over a function that never runs")
    return out, wrong


def plan():
    """{phase: whether it is done}, in the plan's order."""
    with open(os.path.join(ROOT, PLAN)) as f:
        return {p: x == "x" for x, p in re.findall(r"(?m)^- \[( |x)\] \*\*(\d+\.\d+)\b", f.read())}


def references():
    """{(file, name): the references} of the oracle, for the items whose right values it knows."""
    sys.path.insert(0, os.path.join(ROOT, "scripts", "oracle"))
    import refs
    out = collections.defaultdict(list)
    for ref in refs.REFS.values():
        for file, name in ref.rust:
            out[file, name].append(f"`{ref.name}`")
    return {k: ", ".join(v) for k, v in out.items()}


def main():
    args = sys.argv[1:]
    (items, waiting), (done, wrong), phases, exact = everything(), ported(), plan(), references()
    known = {(i.kind, i.file, i.name) for i in items}
    wrong += [f"{where} names {f}: {n}, and 0.2.0 has no such {kind}" for (kind, f, n), where in done.items() if (kind, f, n) not in known]
    wrong += [f"DROPPED has {f}: {n}, and 0.2.0 has nothing like it" for f, n in DROPPED if not any((k, f, n) in known for k in KINDS)]
    wrong += [f"{i.file}: {i.name} is ported and in DROPPED" for i in items if (i.file, i.name) in DROPPED and (i.kind, i.file, i.name) in done]
    there = {(i.file, i.name) for i in items if i.kind == "item"}
    wrong += [f"the oracle's {ref} is for {f}: {n}, and 0.2.0 has no such item" for (f, n), ref in exact.items() if (f, n) not in there]
    wrong += [f"PLAIN has {f}: {n}, and it gives no number" for f in PLAIN for n in PLAIN[f] if not any((i.file, i.name) == (f, n) and i.number for i in items)]
    wrong += [f"{i.file}: {i.name} gives a number, and has neither a reference in the oracle nor a reason in PLAIN"
              for i in items if i.number and (i.file, i.name) not in exact and i.name not in PLAIN.get(i.file, ())]
    wrong += [f"PHASES names {p}, which is no phase of the plan" for p in {i.phase for i in items if i.phase} - set(phases)]
    missing = [i for i in items if (i.kind, i.file, i.name) not in done and (i.file, i.name) not in DROPPED]
    if args[:1] == ["--open"]:
        for i in missing:
            if i.phase == args[1]:
                print(f"{i.kind:8}{i.file}: {i.name}")
        return
    wrong += [f"{i.phase} is done, and {i.kind} {i.file}: {i.name} is not ported" for i in missing if phases.get(i.phase)]

    out = ["# The ledger of the port", "",
           "> Written by `scripts/ledger.py`, which says how it works. The gate checks it with `--check`. Every test, public item and bench of 0.2.0 gets",
           "> a counterpart, or a reason why not. Each is due when the plan ticks its phase. The right values of what computes a number come from the",
           "> [oracle](../guides/oracle.md), by the reference that is named here.", ""]
    kinds = list(TITLES)
    count = lambda some: f"{sum((i.kind, i.file, i.name) in done for i in some)} of {len(some)}" if some else ""
    kept = [i for i in items if (i.file, i.name) not in DROPPED]
    out += ["| Phase | " + " | ".join(TITLES[k] for k in kinds) + " |", "|---|" + "---:|" * len(kinds)]
    for p in phases:
        row = [[i for i in kept if i.phase == p and i.kind == k] for k in kinds]
        if any(row):
            out.append(f"| {p}{', done' if phases[p] else ''} | " + " | ".join(map(count, row)) + " |")
    out += ["| **All** | " + " | ".join(count([i for i in kept if i.kind == k]) for k in kinds) + " |", "", "## Not carried", ""]
    reasons = collections.OrderedDict()
    for key, why in DROPPED.items():
        reasons.setdefault(why, []).append(key)
    for why, keys in reasons.items():
        out.append(f"- {why}: " + ", ".join(f"`{f}`: `{n}`" for f, n in keys))
    out.append(f"- {VIDEO}: the {waiting} tests and items of `src/media.rs` and `src/media/`")
    for k in kinds:
        out += ["", f"## {TITLES[k]}", ""]
        out += ["| File | Name | Phase | Right values | Ported by |", "|---|---|---|---|---|"] if k == "item" else ["| File | Name | Phase | Ported by |", "|---|---|---|---|"]
        for i in items:
            if i.kind == k:
                by = "not carried" if (i.file, i.name) in DROPPED else f"`{done[i.kind, i.file, i.name]}`" if (i.kind, i.file, i.name) in done else ""
                source = exact.get((i.file, i.name), PLAIN.get(i.file, {}).get(i.name, ""))
                out.append(f"| `{i.file}` | `{i.name}` | {i.phase} | " + (f"{source} | " if k == "item" else "") + f"{by} |")
    text = "\n".join(out) + "\n"
    path = os.path.join(ROOT, LEDGER)
    if args == ["--check"]:
        if not os.path.exists(path) or open(path).read() != text:
            wrong.append(f"{LEDGER} is not current: run scripts/ledger.py")
    elif args:
        sys.exit(__doc__)
    else:
        with open(path, "w") as f:
            f.write(text)
    for w in wrong[:40]:
        print(w)
    print(", ".join(f"{count([i for i in kept if i.kind == k])} {TITLES[k].lower()}" for k in kinds) + f"; {len(DROPPED)} not carried; {len(wrong)} wrong")
    sys.exit(bool(wrong))


if __name__ == "__main__":
    main()
