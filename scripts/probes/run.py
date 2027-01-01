#!/usr/bin/env python3
"""Runs a probe of the port plan's M0 on several targets, and says whether they print the same.

    scripts/probes/run.py p4_contacts hisab impetus/impetus-3d     the probe, and the bundles in front of it, on all three targets
    scripts/probes/run.py --only x86_64 p5_json                    on one target
    scripts/probes/run.py --show p6_feelings bhava/bhava-f64       and what it prints on the first

It takes the bundles from the tags in the repositories beside this one (scripts/port-fit.py has the versions), changes none of them,
and works in a temporary folder. qemu runs the aarch64 programs and wine the Windows ones. WASMTIME names a wasmtime.exe for the
probes that need one there. It comes from kiran's.
"""
import concurrent.futures, importlib.util, os, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
spec = importlib.util.spec_from_file_location("fit", os.path.join(ROOT, "scripts", "port-fit.py"))
fit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fit)
RUNNERS = {"x86_64": ("", []), "aarch64": ("--aarch64", ["qemu-aarch64"]), "windows": ("--win", ["wine"])}


def run(probe, bundles, target):
    """What the probe prints on a target, and what is wrong."""
    flag, runner = RUNNERS[target]
    with tempfile.TemporaryDirectory(prefix="probe-") as d:
        texts, stdlib = [], list(fit.STDLIB)
        for b in bundles:
            library, _, name = b.partition("/")
            texts.append((name or library, fit.show(library, f"dist/{name or library}.cyr")))
            fit.leaves(library, name or library, stdlib)
        fit.project(d, texts, stdlib, open(f"{HERE}/{probe}.cyr").read())
        r = subprocess.run(["cyrius", "build", *([flag] if flag else [])], cwd=d, capture_output=True, text=True)
        said = [x for x in (r.stdout + r.stderr).splitlines() if ("error" in x or "warning" in x) and "large static data" not in x]
        made = [x for x in os.listdir(f"{d}/build") if x.startswith("fit")]
        if r.returncode or not made:
            return "", said[:8] or ["it does not build"]
        env = dict(os.environ, WINEDEBUG="-all", WINEPREFIX=os.path.join(ROOT, "build", "gates", "wine"))
        if target == "windows" and "WASMTIME" in env:                                   # as wine knows the files of this machine
            env["WASMTIME"] = "Z:" + os.path.realpath(env["WASMTIME"]).replace("/", "\\")
        elif target != "windows":
            env.pop("WASMTIME", None)
        r = subprocess.run([*runner, f"{d}/build/{made[0]}"], capture_output=True, text=True, env=env, cwd=d, timeout=50)
        return r.stdout.replace("\r", ""), said[:8] + ([f"exit {r.returncode}"] if r.returncode else [])


if __name__ == "__main__":
    args, only, show = sys.argv[1:], list(RUNNERS), False
    while args and args[0].startswith("--"):
        if args[0] == "--only":
            only, args = args[1].split(","), args[2:]
        elif args[0] == "--show":
            show, args = True, args[1:]
        else:
            sys.exit(__doc__)
    if not args:
        sys.exit(__doc__)
    os.makedirs(os.path.join(ROOT, "build", "gates"), exist_ok=True)
    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        out = list(pool.map(lambda t: run(args[0], args[1:], t), only))
    for t, (_, said) in zip(only, out):
        for x in said:
            print(f"[{t}] {x}")
    if show or len(only) == 1:
        print(out[0][0], end="")
    first, same = out[0][0].splitlines(), True
    for t, (text, _) in zip(only[1:], out[1:]):
        lines = text.splitlines()
        alike = bool(first) and lines == first
        same = same and alike
        print(f"{args[0]}: {t} {'prints the same' if alike else 'DIFFERS'}, {len(lines)} lines")
        for a, b in [(a, b) for a, b in zip(first, lines) if a != b][:8]:
            print(f"    {only[0]}: {a}\n    {t}: {b}")
    sys.exit(0 if same and all(o and not s for o, s in out) else 1)
