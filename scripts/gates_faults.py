#!/usr/bin/env python3
"""Plants one fault at a time in a copy of the project, and sees whether scripts/gates.sh objects, by the part that is there for it.

    scripts/gates_faults.py              every fault
    scripts/gates_faults.py elf pe       those of some parts, and those that need several of them

The project itself is only read. The copies are in build/gate-faults, which this deletes. Each part first has to pass with nothing
planted: one that always fails would refuse every fault. In the copies wine keeps the folder that gates.sh made for it. JOBS copies
at a time, 4 otherwise. It comes from kiran's (1d1a638)."""
import concurrent.futures, os, shutil, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
COPIES = os.path.join(ROOT, "build", "gate-faults")
NOTHING = "nothing"
MAIN = "    test_ganita();\n"
CHECK = '    assert_eq(bits(root), 0x3FF6A09E667F3BCD, "the square root of 2 = 1.414213562373095048...");\n'
ONE = "# One.\n#must_use\nfn one(): i64 { return 1; }\n\n"          # whoever calls it without using it gets a warning
ASKED = '    if (asked("rng.f64") == 1) {\n        var r = JoshuaRng { word[0] };\n        put_f64(joshua_rng_f64(&r));\n'      # where tests/answers.cyr answers one
LOOP = "        if (known() == 0) { str_builder_putc(said, 45); }\n"
PLAN, LEDGER, REFS = "docs/development/joshua-port-plan.md", "docs/development/ledger.md", "scripts/oracle/refs.py"

MARKED = '''# marked.tcyr — ports a test in a function that nothing calls.

# rust src/world.rs: world_despawn
fn test_despawn() {
    assert_eq(1, 1, "one is one");
    return 0;
}

# The harness.
fn main(): i64 {
    alloc_init();
    assert_eq(1, 1, "one is one");
    return assert_summary();
}

var r = main();
sys_exit_group(r);
'''
FUZZER = '''# reach.fcyr — goes to a block's end, or past it.

# The harness.
fn main(): i64 {
    alloc_init();
    var p = alloc(16);
    %s
    return %s;
}

var r = main();
sys_exit_group(r);
'''
BENCH = '''# idle.bcyr — times a call that does nothing.

# What is timed.
fn idle(): i64 { return 0; }

# The harness.
fn main(): i64 {
    alloc_init();
    var b = bench_new("idle");
    bench_batch_start(b);
    for (var i = 0; i < 1000; i = i + 1) { idle(); }
    bench_batch_stop(b, 1000);
    bench_report(b);
    return %s;
}

var r = main();
sys_exit_group(r);
'''
SILENT = '''# silent.tcyr — a suite that ends before it says how it went.

# The harness.
fn main(): i64 {
    alloc_init();
    if (load8("a") == 97) { return 0; }
    return assert_summary();
}

var r = main();
sys_exit_group(r);
'''

def on(macro, code):
    """The code in the scaffold's suite, for one target only."""
    return ("tests/scaffold.tcyr", CHECK, CHECK + f"#ifdef {macro}\n{code}#endif\n")


# (part, what is planted, [(file, old text or None for a new file, new text)], what the gate has to say)
FAULTS = [
    *((p, NOTHING, [], None) for p in ("hygiene", "ledger", "oracle", "dist", "truth", "elf", "bounds", "aarch64", "pe", "bench", "fuzz")),
    ("hygiene", "an edited file in lib/", [("lib/vec.cyr", "\n", "\n# edited\n")], "=== lock: FAILED"),
    ("hygiene", "a badly formatted line", [("src/main.cyr", "    alloc_init();", "      alloc_init();")], "format of src/main.cyr"),
    ("hygiene", "a line that is too long", [("src/main.cyr", "# Prints that line;", "#" + " long" * 25 + "\n# Prints that line;")], "lint of src/main.cyr"),
    ("hygiene", "a function without a comment", [("src/main.cyr", "var r = main();", "fn idle() { return 0; }\n\nvar r = main();")], "without a comment"),
    ("hygiene", "a warning in the program", [("src/main.cyr", "# Prints that line;", ONE + "# Prints that line;"), ("src/main.cyr", "    return 0;", "    one();\n    return 0;")], "warnings in the program"),
    ("hygiene", "a program that ends with an error", [("src/main.cyr", "    return 0;", "    return 3;")], "does not run"),
    ("hygiene", "a link to a file that is not there", [("CONTRIBUTING.md", "## Setup", "[here](docs/nowhere.md)\n\n## Setup")], "there is no docs/nowhere.md"),
    ("hygiene", "a link to a heading that is not there", [("CONTRIBUTING.md", "## Setup", "[here](README.md#nowhere)\n\n## Setup")], "has no heading #nowhere"),
    ("hygiene", "a link to a file beside this project", [("CONTRIBUTING.md", "## Setup", "[here](../kiran/README.md)\n\n## Setup")], "is outside of this repository"),
    ("ledger", "a comment that names no test", [("tests/scaffold.tcyr", "# The harness.", "# rust src/world.rs: world_respawn\n# The harness.")], "has no such test"),
    ("ledger", "a test that never runs", [("tests/marked.tcyr", None, MARKED)], "never runs"),
    ("ledger", "a phase that is ticked and not ported", [(PLAN, "- [ ] **9.2**", "- [x] **9.2**")], "9.2 is done, and"),
    ("ledger", "a ledger that is not current", [(LEDGER, "| 2.1 |", "| 2.2 |")], "is not current"),
    ("ledger", "a number that nobody knows the right value of", [(REFS, "simulation.rs: SimulationConfig::dt", "simulation.rs: SimulationConfig::new")], "SimulationConfig::dt gives a number"),
    ("ledger", "a rule that fits nothing", [("scripts/ledger.py", '("src/replay.rs", r"", "3.2")', '("src/replay.rs", r"", "3.2"), ("src/replays.rs", r"", "3.2")')], "rules that fit nothing"),
    ("oracle", "a wrong digit of pi", [("scripts/oracle/exact.py", "_atan_inverse(239, p + 8)", "_atan_inverse(238, p + 8)")], "exact arithmetic"),
    ("oracle", "a mistake in a reference", [(REFS, "4 + 8 * Q(second", "4 + 9 * Q(second")], "the two methods differ"),
    ("oracle", "a comparison that sees nothing", [("scripts/oracle/cross.py", "    sys.exit(wrong > 0)", "    sys.exit(0)")], "a fault in the oracle gets past it"),
    ("oracle", "a judge that lets all pass", [("scripts/oracle/sweep.py", "if f.within(got, x):", "if True:")], "the judge"),
    ("hygiene", "a suite that doesn't compile", [("tests/settings.tcyr", "# The harness.", "fn half(\n# The harness.")], "tests/settings.tcyr"),
    ("dist", "a bundle that is not current", [("dist/joshua.cyr", "0x9E3779B97F4A7C15", "0x9E3779B97F4A7C16")], "dist/ is not current"),
    ("hygiene", "a module that one of the two lists doesn't have", [("cyrius.cyml", '[lib]\nmodules = [\n    "src/text.cyr",', '[lib]\nmodules = [')], "have other modules"),
    ("dist", "a bundle that does something else", [("tests/consumer.cyr", "!= 0x4B44ABF9", "== 0x4B44ABF9")], "goes wrong"),
    ("dist", "a module that the bundle doesn't say it needs", [("dist/joshua.deps", "random\n", "")], "dist/ is not current"),
    ("dist", "a function for logging that is not there", [("tests/consumer.cyr", "joshua_log_init();", "joshua_log_begin();")], "does not build with dist/ -D JOSHUA_LOGGING"),
    ("truth", "an answer that is wrong", [("tests/answers.cyr", ASKED, ASKED.replace("word[0]", "word[0] ^ 1"))], "an answer past 1 ulp"),
    ("truth", "a product that is off by its last digits", [("src/rng.cyr", "f64_fma(to, u, -b);", "0.0;")], "an answer past 1 ulp"),
    ("truth", "a range that reaches its end", [("src/rng.cyr", "if (x >= high && low < high)", "if (x > high && low < high)")], "an answer past 1 ulp"),
    ("truth", "a radius that counts as its f64", [("src/reach.cyr", "return _joshua_within_exactly(p, q, radius);", "return 1;")], "an answer past 1 ulp"),
    ("truth", "a walk that arrives a tick late", [("src/walk.cyr", "if (x[0] <= 0.0) { w.arrives = w.arrives - 1; }", "")], "an answer past 1 ulp"),
    ("truth", "a function that is ported and not answered for", [("tests/answers.cyr", 'asked("rng.f64")', 'asked("rng.f63")')], "or none"),
    ("truth", "a function of the port's own that is not answered for", [("tests/answers.cyr", 'asked("setting.written")', 'asked("setting.read")')], "or none"),
    ("truth", "a program that answers too much", [("tests/answers.cyr", LOOP, LOOP + "        if (word[0] == 0) { str_builder_putc(said, 10); }\n")], "or none"),
    ("elf", "a check that fails", [("tests/scaffold.tcyr", "0xBFE62E42FEFA39EF", "0xBFE62E42FEFA39EE")], "scaffold on elf"),
    ("elf", "a tick whose length is rounded before it is counted", [("src/clock.cyr", "f64_from(ticks * c.whole) / c.parts", "f64_from(ticks) * (f64_from(c.whole) / c.parts)")], "simulation on elf"),
    ("elf", "IDs that a saved simulation forgets to have given out", [("src/simulation.cyr", "    s.ids_issued = _joshua_json_need_whole(d, v, \"ids_issued\")?;", "    _joshua_json_need_whole(d, v, \"ids_issued\")?;")], "creatures-saved on elf"),
    ("elf", "an input of another tick that nobody minds", [("src/replay.cyr", "if (input.tick != f.tick) {", "if (input.tick < 0) {")], "replay on elf"),
    ("elf", "a walk that goes on otherwise after loading", [("src/npc.cyr", "    w.done2 = x[0];", "    w.done2 = 0.0;")], "acting on elf"),
    ("elf", "a rule that says its words in every tick", [("src/npc.cyr", "(n.goes_on == 0 && n.strategy.kind != JOSHUA_REASONING_RULE_BASED)", "n.goes_on == 0")], "acting on elf"),
    ("elf", "a suite that ends early", [("tests/silent.tcyr", None, SILENT)], "silent"),
    ("elf", "a warning in a suite", [("tests/scaffold.tcyr", "# The harness.", ONE + "# The harness."), ("tests/scaffold.tcyr", MAIN, MAIN + "    one();\n")], "warnings in scaffold on elf"),
    ("bounds", "a subscript past the end", [("tests/scaffold.tcyr", CHECK, CHECK + "    var few: i64[2];\n    var k = 2 + load8(\"\");\n    few[k] = 0;\n")], "scaffold on bounds"),
    ("aarch64", "a check that fails on aarch64 alone", [on("CYRIUS_ARCH_AARCH64", '    assert_eq(1, 2, "only here");\n')], "scaffold on aarch64"),
    ("pe", "a check that fails on Windows alone", [on("CYRIUS_TARGET_WIN", '    assert_eq(1, 2, "only here");\n')], "scaffold on pe"),
    ("elf aarch64", "another line on aarch64, without a failure", [on("CYRIUS_ARCH_AARCH64", '    println("=== other ===");\n')], "=== same on aarch64: FAILED"),
    ("elf pe", "another line on Windows, without a failure", [on("CYRIUS_TARGET_WIN", '    println("=== other ===");\n')], "=== same on pe: FAILED"),
    ("elf aarch64", "an answer that is another one on aarch64", [("tests/answers.cyr", ASKED, ASKED + "#ifdef CYRIUS_ARCH_AARCH64\n        put_int(1);\n#endif\n")], "=== same on aarch64: FAILED"),
    ("bench", "a benchmark that ends with an error", [("tests/idle.bcyr", None, BENCH % "3")], "the benchmarks in"),
    ("fuzz", "a text that is a byte longer than its room", [("src/text.cyr", "    if (n < t.room - t.len) {", "    if (n <= t.room - t.len) {")], "fuzzing, tests/errors.fcyr"),
    ("fuzz", "an entity that is replaced and not given back", [("src/world.cyr", "if (old != e) { joshua_entity_free(old); }", "if (old == e) { joshua_entity_free(old); }")], "fuzzing, tests/world.fcyr"),
    ("fuzz", "a search that forgets who stands at the edge", [("src/reach.cyr", "return far < radius; }", "return far < radius; }\n    if (radius > 1.0) { return 0; }")], "fuzzing, tests/world.fcyr"),
    ("fuzz", "a clock that has no time at tick 0", [("src/clock.cyr", "    c.parts = 1.0;", "    c.parts = 0.0;")], "fuzzing, tests/simulation.fcyr"),
    ("fuzz", "an event that is lost in loading", [("src/event.cyr", "        vec_push_a(fl_allocator(), list, e);\n    }\n    d.list = 0;", "        if (i > 0) { vec_push_a(fl_allocator(), list, e); } else { joshua_tick_event_free(e); }\n    }\n    d.list = 0;")], "fuzzing, tests/"),
    ("fuzz", "a player that plays a frame twice after a gap", [("src/replay.cyr", "if (f.tick <= tick) { low = middle + 1; }", "if (f.tick < tick) { low = middle + 1; }")], "fuzzing, tests/replay.fcyr"),
    ("elf", "a word in a scene that nobody knows", [("src/json.cyr", "if (d.by_hand == 0) { return Ok(0); }", "if (d.by_hand < 2) { return Ok(0); }")], "scene on elf"),
    ("elf", "a scene that is loaded in part", [("src/scene.cyr", "joshua_world_despawn(w, joshua_entity_id(vec_get(made, k)))", "joshua_entity_of(0)")], "scene on elf"),
    ("elf", "a seed that stays after a scene was refused", [("src/scene.cyr", "        sim.config.seed = seed;", "        sim.config.seed = sim.config.seed;")], "scene on elf"),
    ("fuzz", "a template whose properties win", [("src/scene.cyr", "if (order < 0) {\n            list = from;", "if (order <= 0) {\n            list = from;")], "fuzzing, tests/scene.fcyr"),
    ("fuzz", "a text in CYML that is somebody else's", [("src/scene.cyr", "_joshua_scene_cyml_text(d, bayan_cyml_entry_body(e), bayan_cyml_entry_body_len(e))", "_joshua_scene_cyml_text(d, bayan_cyml_entry_body(e), bayan_cyml_entry_body_len(e) - 1)")], "fuzzing, tests/scene.fcyr"),
    ("elf", "a deletion that is undone at the end of the list", [("src/scene_editor.cyr", "if (c.has_next == 1) { next = _joshua_editor_change_next(c); }", "if (c.has_next == 2) { next = _joshua_editor_change_next(c); }")], "scene_editor on elf"),
    ("elf", "a selection in which each snaps by itself", [("src/scene_editor.cyr", "if (snaps == 1 && i == 0) {", "if (snaps == 1) {")], "scene_editor on elf"),
    ("elf", "a table that keeps the marks of those who have gone", [("src/world.cyr", "        map_clear(w.index);\n", "")], "scene_editor on elf"),
    ("elf", "selecting that counts as a change", [("src/scene_editor.cyr", "return e.saved_at < 0 || _joshua_scene_editor_changes(e, e.saved_at) == 1;", "return e.saved_at != vec_len(e.undo);")], "scene_editor on elf"),
    ("truth", "a place between two points that goes to the nearer one to 0", [("src/grid.cyr", "+ 2.0 * low >= 0.0) { n = n + 1; }", "+ 2.0 * low > 0.0) { n = n + 1; }"), ("src/grid.cyr", "f64_from(whole) + 0.5));", "f64_from(whole) + 0.49));")], "an answer past 1 ulp"),
    ("fuzz", "a command that failed and is another one then", [("src/scene_editor.cyr", "if (g.said != 0) { _joshua_editor_unsay(g.said); }", "if (g.said != 0) { vec_free_a(fl_allocator(), g.said); }")], "fuzzing, tests/scene_editor.fcyr"),
    ("fuzz", "somebody who comes back beside their place", [("src/world.cyr", "{ return vec_len(w.slots); }\n    return at;", "{ return vec_len(w.slots); }\n    return at + 1;")], "fuzzing, tests/scene_editor.fcyr"),
    ("fuzz", "who hears by where others are now", [("src/npc.cyr", "        a.place = e.position;", "        a.place = *joshua_entity_position(joshua_world_next(w, &v));")], "fuzzing, tests/acting.fcyr"),
    ("hygiene", "a module that is in no bundle", [("cyrius.cyml", '    "src/contagion.cyr",\n', "")], "is in no bundle"),
    ("hygiene", "a suite of a bundle that lacks one of its modules", [("tests/feelings_logging/test.cyml", '    "../../src/contagion.cyr",\n', "")], "tests/feelings_logging/test.cyml and [lib.feelings]"),
    ("dist", "a second bundle that does something else", [("tests/consumer_feelings.cyr", "mood.joy < 0.1499", "mood.joy > 0.1499")], "consumer_feelings.cyr goes wrong"),
    ("truth", "a mood that spreads by the tick", [("src/contagion.cyr", "_joshua_pace_know(&pace, c.tick_rate_hz, c.time_scale, 0.0)", "_joshua_pace_know(&pace, 60, 1.0, 0.0)")], "an answer past 1 ulp"),
    ("truth", "a threat near the edge of a radius that is its f64", [("src/fade.cyr", "+ (beyond - rest);", "- rest;")], "an answer past 1 ulp"),
    ("elf", "a mood that is rounded in every tick", [("src/fade.cyr", "    if (on == 0 || held", "    if (on < 2 || held")], "feelings-feelings on elf"),
    ("elf", "a joy that fades though its cause goes on", [("src/fade.cyr", "if (((f.held >> e) & 1) == 1) {", "if (((f.held >> e) & 1) == 2) {")], "feelings-feelings on elf"),
    ("elf", "feelings that take a tick for what the NPC was told", [("src/npc.cyr", "_joshua_npc_tick_of(a.npc, w, tick, c.tick_rate_hz, c.time_scale, err)", "joshua_npc_tick(a.npc, w, tick, err)")], "feelings-feelings on elf"),
    ("elf", "a joy of 7 in a file", [("src/json.cyr", "    if (same == 1) { return Ok(0); }", "    if (same < 2) { return Ok(0); }")], "creatures-saved on elf"),
    ("elf", "a sum next to the middle that nobody looks at again", [("src/contagion.cyr", "    return least == most;", "    return 1;")], "feelings-contagion on elf"),
    ("fuzz", "moods that are caught in the order of the list", [("src/contagion.cyr", "        rest = low;\n", "        rest = 0.0;\n")], "fuzzing, tests/feelings/feelings.fcyr"),
    ("fuzz", "a mood that a saved NPC has had for a tick longer", [("src/feelings.cyr", '    if (fade.ticks > fade.tick) {', '    fade.tick = fade.tick + 1;\n    if (fade.ticks > fade.tick) {')], "fuzzing, tests/feelings/feelings.fcyr"),
    ("fuzz", "what is remembered of a threat and not given back", [("src/npc.cyr", "        vec_free_a(fl_allocator(), felt);\n", "")], "fuzzing, tests/feelings/feelings.fcyr"),
    ("hygiene", "a suite of two bundles that has only one", [("tests/rivals/test.cyml", '    "../../src/drive.cyr",\n    "../../src/flight.cyr",\n    "../../src/creature.cyr",\n', "")], "tests/rivals/test.cyml and [lib.feelings lib.creatures]"),
    ("dist", "a third bundle that does something else", [("tests/consumer_creatures.cyr", "JNT_INSTINCT_TYPE_HUNGER) > f32_from(0.3)", "JNT_INSTINCT_TYPE_HUNGER) < f32_from(0.3)")], "consumer_creatures.cyr goes wrong"),
    ("truth", "a drive that is a sum of f32s", [("src/drive.cyr", "    d.at = level;\n    jnt_drive_level_new(", "    _joshua_drive_set(d, level);\n    jnt_drive_level_new(")], "an answer past 1 ulp"),
    ("truth", "who flees only 14 units", [("src/flight.cyr", '"x+15*(u+v)', '"x+14*(u+v)')], "an answer past 1 ulp"),
    ("truth", "who turns away from a place exactly 5 units away too late", [("src/flight.cyr", "_joshua_within(at, to, 5.0)", "_joshua_within(at, to, 4.99)")], "an answer past 1 ulp"),
    ("elf", "eating that begins in every tick", [("src/npc.cyr", "(n.goes_on == 0 && n.strategy.kind != JOSHUA_REASONING_RULE_BASED)", "n.strategy.kind != JOSHUA_REASONING_RULE_BASED")], "acting on elf"),
    ("elf", "a deer that starves at a fence", [("src/creature.cyr", "_joshua_creature_missed(c, joshua_entity_id(e)) == 1) { continue; }", "_joshua_creature_missed(c, joshua_entity_id(e)) == 2) { continue; }")], "creatures-creatures on elf"),
    ("elf", "a creature for an NPC that doesn't listen", [("src/creature.cyr", "if (kind == JOSHUA_REASONING_SCRIPTED || kind == JOSHUA_REASONING_RULE_BASED) {", "if (kind == JOSHUA_REASONING_RULE_BASED) {")], "creatures-creatures on elf"),
    ("elf", "a drive in a file that has come about otherwise", [("src/creature.cyr", "if (x.at == f32_to(one.drive.value) && ended == 0) { return Ok(0); }", "if (ended == 0) { return Ok(0); }")], "creatures-saved on elf"),
    ("elf", "a rival that nobody fears", [("src/npc.cyr", "    _joshua_npc_dislikes = dislikes;", "    _joshua_npc_dislikes = 0;")], "rivals-rivals on elf"),
    ("fuzz", "a creature that forgets when it has missed something", [("src/creature.cyr", "_joshua_creature_miss(c, id.high, id.low, age);", "_joshua_creature_miss(c, id.high, id.low, 0);")], "fuzzing, tests/creatures/creatures.fcyr"),
    ("dist", "a fourth bundle that does something else", [("tests/consumer_navigation.cyr", "joshua_entity_position(body).x != 1.25", "joshua_entity_position(body).x == 1.25")], "consumer_navigation.cyr goes wrong"),
    ("truth", "a cell that a division has missed by one", [("src/cells.cyr", "    if (to >= 0.0) { n = n + 1; }", "")], "another decision"),
    ("truth", "the middle of a cell without what the division leaves", [("src/cells.cyr", "_joshua_difference_off(corner, -far, at) + rest)", "_joshua_difference_off(corner, -far, at))")], "an answer past 1 ulp"),
    ("truth", "a length that is a sum of f64s", [("src/path.cyr", "        _joshua_pair_sum(&sum, &sum, &leg);", "        sum.a = sum.a + leg.a;")], "an answer past 1 ulp"),
    ("elf", "a way that begins in the middle of a cell", [("src/navigator.cyr", "{ added = joshua_route_add(w, from); }", "{ added = joshua_route_add(w, at_middle(n, from)); }"), ("src/navigator.cyr", "# Fails because there is no way, or none of the two places.\n", "# The middle of the cell of a place.\nfn at_middle(n: *JoshuaNavigator, p: *HVec3d): i64 {\n    var c: RaastaGridPos;\n    var t, v = joshua_navigator_world_to_grid(n, p, &c, 0);\n    t, v = joshua_navigator_grid_to_world(n, &c, p, 0);\n    return p;\n}\n\n# Fails because there is no way, or none of the two places.\n")], "navigation-navigation on elf"),
    ("elf", "a way at the height of the grid", [("src/navigator.cyr", "        p.y = from.y;\n", "")], "navigation-navigation on elf"),
    ("elf", "a search without memory that says there is no way", [("src/navigator.cyr", "    if (many == _JOSHUA_NO_ROOM) { return -1; }\n    if (many <= 0) { return 0; }", "    if (many <= 0) { return 0; }")], "navigation-navigation on elf"),
    ("elf", "a path in a file that is longer than it is", [("src/path.cyr", "    if (p.total_distance == total[0]) { return Ok(p); }", "    if (p.total_distance <= total[0]) { return Ok(p); }")], "navigation-saved on elf"),
    ("elf", "a saved map whose cells are of two sizes", [("src/navigator.cyr", "    if (t == Ok && _joshua_navigator_fits(n) == 0) {", "    if (t == Ok && _joshua_navigator_fits(n) == 2) {")], "navigation-saved on elf"),
    ("elf", "true and false that are the same in a file", [("src/json.cyr", "same = bayan_json_v_bool(x) == bayan_json_v_bool(y);", "same = bayan_json_v_bool(x) != bayan_json_v_bool(y);")], "navigation-saved on elf"),
    ("fuzz", "a way that leads from the goal to the start", [("src/navigator.cyr", "joshua_navigator_grid(n), ends, ends + 1,", "joshua_navigator_grid(n), ends + 1, ends,")], "fuzzing, tests/navigation/navigation.fcyr"),
    ("fuzz", "a write past the end, in a folder", [("tests/logging/reach.fcyr", None, FUZZER % ("store64(p + 16, 1);\n    assert_eq(1, 1, \"one\");", "assert_summary()"))], "fuzzing"),
    ("fuzz", "a read past the end", [("tests/reach.fcyr", None, FUZZER % ("fmt_int(load64(p + 16));\n    println(\"\");\n    assert_eq(1, 1, \"one\");", "assert_summary()"))], "fuzzing"),
    ("fuzz", "a harness that does not look at its last block", [("tests/reach.fcyr", None, FUZZER % ("store64(p + 16, 1);", "0"))], "ends without assert_summary()"),
]


def edit(where, file, old, new):
    path = os.path.join(where, file)
    if old is None:
        with open(path, "w") as f:
            f.write(new)
        return
    with open(path) as f:
        text = f.read()
    if old not in text:
        raise SystemExit(f"gates_faults.py: {file} has no {old[:60]!r}")
    with open(path, "w") as f:
        f.write(text.replace(old, new, 1))


def stale(edits):
    """What can't be planted, because the project has changed. Each edit of a file sees what those before it made of it."""
    texts = {}
    for file, old, new in edits:
        path = os.path.join(ROOT, file)
        if old is None:
            texts[file] = new
            continue
        text = texts.get(file) or open(path).read()
        if old not in text:
            return f"{file} has no {old[:60]!r}"
        texts[file] = text.replace(old, new, 1)
    return None


def plant(job):
    k, (parts, what, edits, says) = job
    where = os.path.join(COPIES, str(k))
    shutil.copytree(ROOT, where, ignore=lambda d, names: [n for n in names if n in (".git", "build", "__pycache__") or os.path.join(d, n) == os.path.join(ROOT, "rust-old")])
    os.symlink(os.path.join(ROOT, "rust-old"), os.path.join(where, "rust-old"))
    os.makedirs(os.path.join(where, "build"))
    for e in edits:
        edit(where, *e)
    env = dict(os.environ, JOBS="2", CASES="3")
    if os.path.isfile(os.path.join(ROOT, "build", "gates", "wine", "system.reg")):
        env["WINEPREFIX"] = os.path.join(ROOT, "build", "gates", "wine")
    r = subprocess.run(["bash", "scripts/gates.sh", *parts.split()], cwd=where, env=env, capture_output=True, text=True)
    out = r.stdout + r.stderr
    shutil.rmtree(where)
    if "SKIPPED" in out:
        return parts, what, True, "not looked at: " + next(x for x in out.splitlines() if "SKIPPED" in x).strip()
    if says is None:
        return parts, what, r.returncode == 0, "passes" if r.returncode == 0 else "REFUSED, though nothing is wrong:\n" + out[-900:]
    good = r.returncode != 0 and says in out
    return parts, what, good, "refused" if good else ("GOT PAST THE GATE" if r.returncode == 0 else f"refused, but not by {says!r}:\n{out[-900:]}")


def main():
    asked = sys.argv[1:]
    jobs = [(k, f) for k, f in enumerate(FAULTS) if not asked or set(f[0].split()) <= set(asked)]
    if not jobs:
        sys.exit(__doc__)
    old = [f"{f[1]}: {why}" for _, f in jobs if (why := stale(f[2]))]
    if old:                                          # before minutes are spent on the others
        sys.exit("gates_faults.py: these can't be planted any more\n" + "\n".join(old))
    shutil.rmtree(COPIES, ignore_errors=True)
    wine = dict(os.environ, WINEPREFIX=os.path.join(ROOT, "build", "gates", "wine"), WINEDEBUG="-all")
    server = shutil.which("wineserver") if any("pe" in f[0].split() for _, f in jobs) and os.path.isfile(os.path.join(wine["WINEPREFIX"], "system.reg")) else None
    if server:                                       # one that stays: the copies share it, and one that leaves can take a program with it
        subprocess.run([server, "-w"], env=wine)
        subprocess.run([server, "-p"], env=wine)
    missed = 0
    try:
        with concurrent.futures.ThreadPoolExecutor(int(os.environ.get("JOBS", 4))) as pool:
            for parts, what, good, how in pool.map(plant, jobs):
                missed += not good
                print(f"{parts:12}{what}: {how}", flush=True)
    finally:                                         # whatever happens, or the next gates find a server that isn't theirs
        if server:
            subprocess.run([server, "-k"], env=wine)
        shutil.rmtree(COPIES, ignore_errors=True)
    planted = sum(f[3] is not None for _, f in jobs)
    print(f"{planted} faults planted, {missed} wrong")
    sys.exit(missed > 0)


if __name__ == "__main__":
    main()
