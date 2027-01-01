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
    *((p, NOTHING, [], None) for p in ("hygiene", "elf", "bounds", "aarch64", "pe")),
    ("hygiene", "an edited file in lib/", [("lib/vec.cyr", "\n", "\n# edited\n")], "=== lock: FAILED"),
    ("hygiene", "a badly formatted line", [("src/main.cyr", "    alloc_init();", "      alloc_init();")], "format of src/main.cyr"),
    ("hygiene", "a line that is too long", [("src/main.cyr", "# Prints that line;", "#" + " long" * 25 + "\n# Prints that line;")], "lint of src/main.cyr"),
    ("hygiene", "a function without a comment", [("src/main.cyr", "var r = main();", "fn idle() { return 0; }\n\nvar r = main();")], "without a comment"),
    ("hygiene", "a warning in the program", [("src/main.cyr", "# Prints that line;", ONE + "# Prints that line;"), ("src/main.cyr", "    return 0;", "    one();\n    return 0;")], "warnings in the program"),
    ("hygiene", "a program that ends with an error", [("src/main.cyr", "    return 0;", "    return 3;")], "does not run"),
    ("hygiene", "a link to a file that is not there", [("CONTRIBUTING.md", "## Setup", "[here](docs/nowhere.md)\n\n## Setup")], "there is no docs/nowhere.md"),
    ("hygiene", "a link to a heading that is not there", [("CONTRIBUTING.md", "## Setup", "[here](README.md#nowhere)\n\n## Setup")], "has no heading #nowhere"),
    ("hygiene", "a link to a file beside this project", [("CONTRIBUTING.md", "## Setup", "[here](../kiran/README.md)\n\n## Setup")], "is outside of this repository"),
    ("elf", "a check that fails", [("tests/scaffold.tcyr", "0xBFE62E42FEFA39EF", "0xBFE62E42FEFA39EE")], "scaffold on elf"),
    ("elf", "a suite that ends early", [("tests/silent.tcyr", None, SILENT)], "silent"),
    ("elf", "a warning in a suite", [("tests/scaffold.tcyr", "# The harness.", ONE + "# The harness."), ("tests/scaffold.tcyr", MAIN, MAIN + "    one();\n")], "warnings in scaffold on elf"),
    ("bounds", "a subscript past the end", [("tests/scaffold.tcyr", CHECK, CHECK + "    var few: i64[2];\n    var k = 2 + load8(\"\");\n    few[k] = 0;\n")], "scaffold on bounds"),
    ("aarch64", "a check that fails on aarch64 alone", [on("CYRIUS_ARCH_AARCH64", '    assert_eq(1, 2, "only here");\n')], "scaffold on aarch64"),
    ("pe", "a check that fails on Windows alone", [on("CYRIUS_TARGET_WIN", '    assert_eq(1, 2, "only here");\n')], "scaffold on pe"),
    ("elf aarch64", "another line on aarch64, without a failure", [on("CYRIUS_ARCH_AARCH64", '    println("=== other ===");\n')], "=== same on aarch64: FAILED"),
    ("elf pe", "another line on Windows, without a failure", [on("CYRIUS_TARGET_WIN", '    println("=== other ===");\n')], "=== same on pe: FAILED"),
    ("bench", "nothing, in a file with a benchmark", [("tests/idle.bcyr", None, BENCH % "0")], None),
    ("bench", "a benchmark that ends with an error", [("tests/idle.bcyr", None, BENCH % "3")], "the benchmarks in"),
    ("fuzz", "nothing, in a harness that stays inside", [("tests/reach.fcyr", None, FUZZER % ("store64(p + 8, 1);\n    assert_eq(load64(p + 8), 1, \"inside\");", "assert_summary()"))], None),
    ("fuzz", "a write past the end", [("tests/reach.fcyr", None, FUZZER % ("store64(p + 16, 1);\n    assert_eq(1, 1, \"one\");", "assert_summary()"))], "fuzzing"),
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


def plant(job):
    k, (parts, what, edits, says) = job
    where = os.path.join(COPIES, str(k))
    shutil.copytree(ROOT, where, ignore=lambda d, names: [n for n in names if n in (".git", "build", "__pycache__") or os.path.join(d, n) == os.path.join(ROOT, "rust-old")])
    os.symlink(os.path.join(ROOT, "rust-old"), os.path.join(where, "rust-old"))
    os.makedirs(os.path.join(where, "build"))
    for e in edits:
        edit(where, *e)
    env = dict(os.environ, JOBS="2")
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
    shutil.rmtree(COPIES, ignore_errors=True)
    missed = 0
    with concurrent.futures.ThreadPoolExecutor(int(os.environ.get("JOBS", 4))) as pool:
        for parts, what, good, how in pool.map(plant, jobs):
            missed += not good
            print(f"{parts:12}{what}: {how}", flush=True)
    shutil.rmtree(COPIES, ignore_errors=True)
    planted = sum(f[3] is not None for _, f in jobs)
    print(f"{planted} faults planted, {missed} wrong")
    sys.exit(missed > 0)


if __name__ == "__main__":
    main()
