#!/usr/bin/env python3
"""Which of joshua's bundles fit in one Cyrius program: builds an empty program around the libraries of each combination.

    scripts/port-fit.py                       each feature alone, on x86_64
    scripts/port-fit.py --targets             each feature alone, on aarch64 and Windows
    scripts/port-fit.py --all                 everything that joshua 1.0.0 uses at once, on every target that can
    scripts/port-fit.py --names               names that two libraries define
    scripts/port-fit.py physics,audit ...     combinations

For docs/development/joshua-port-plan.md, §2.2. What it finds holds for the versions below and for no other: run it again when
the pin of cyrius or a library moves. It reads the bundles from the tags in the repositories beside this one, changes none of
them, and works in a temporary folder. A function that a library calls and nobody defines is told, as the compiler only warns.
It comes from kiran's.
"""
import concurrent.futures, os, re, subprocess, sys, tempfile

REPOS = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CYRIUS = "6.7.24"
TAGS = dict(x.split() for x in """hisab 3.6.2;kiran 2.0.2;impetus 2.1.1;bhava 3.2.0;jantu 2.2.0;raasta 2.1.1;majra 2.13.5;kavach 3.14.11
libro 2.15.0;t-ron 2.2.6;hoosh 3.0.7;sigil 3.14.10;bote 3.9.0;patra 1.17.3""".replace("\n", ";").split(";"))
FEATURES = {k: v.split() for k, v in {
    "engine": "kiran", "physics": "impetus/impetus-3d", "feelings": "bhava/bhava-f64", "creatures": "jantu", "navigation": "raasta",
    "scripts": "kavach/kavach-wasm", "scripts-lua": "kavach/kavach-confine", "ai": "hoosh/hoosh-client",
    "guard": "sigil patra libro bote/bote-core t-ron", "net": "majra", "audit": "sigil patra libro"}.items()}
ALL = [f for f in FEATURES if f != "scripts-lua"]                                  # its bundle has most of what the other one has
STDLIB = """string fmt alloc io vec str syscalls math ganita freelist result tagged mmap sakshi chrono hashmap thread_local
fnptr bayan args float_text process random heap fs sort sys sync""".split()
TARGETS = ("", "--aarch64", "--win")


def show(library, path):
    r = subprocess.run(["git", "-C", f"{REPOS}/{library}", "show", f"{TAGS[library]}:{path}"], capture_output=True)
    return r.stdout.decode() if r.returncode == 0 else None


def bundles(features):
    """(library, bundle) of the features, hisab first, each once."""
    out = [("hisab", "hisab")]
    for f in features:
        for b in FEATURES[f]:
            library, _, bundle = b.partition("/")
            if (library, bundle or library) not in out:
                out.append((library, bundle or library))
    return out


def leaves(library, bundle, known):
    """Adds the modules of the stdlib that a bundle needs to the known ones."""
    for leaf in (show(library, f"dist/{bundle}.deps") or "").splitlines():
        if leaf.strip() and not leaf.startswith("#") and leaf.strip() not in known:
            known.append(leaf.strip())


def project(d, texts, stdlib, program):
    """Writes a project into the folder d: the bundles, and a program behind them."""
    os.makedirs(f"{d}/build")
    with open(f"{d}/cyrius.cyml", "w") as f:
        f.write(f'[package]\nname = "fit"\nversion = "0.0.0"\ncyrius = "{CYRIUS}"\n[build]\nentry = "main.cyr"\n'
                f'output = "build/fit"\ndce = true\n[deps]\nstdlib = [{", ".join(chr(34) + x + chr(34) for x in stdlib)}]\n')
    with open(f"{d}/main.cyr", "w") as f:
        f.write("".join(f'include "lib/{b}.cyr"\n' for b, _ in texts) + program)
    subprocess.run(["cyrius", "deps"], cwd=d, capture_output=True)
    for b, text in texts:
        with open(f"{d}/lib/{b}.cyr", "w") as f:
            f.write(text)


def fit(job):
    features, flag = job
    name = f"{'+'.join(features)}{' ' + flag if flag else ''}: "
    with tempfile.TemporaryDirectory(prefix="port-fit-") as d:
        texts, stdlib = [], list(STDLIB)
        for library, bundle in bundles(features):
            text = show(library, f"dist/{bundle}.cyr")
            if text is None:
                return name + f"no dist/{bundle}.cyr in {library} {TAGS[library]}"
            texts.append((bundle, text))
            leaves(library, bundle, stdlib)
        project(d, texts, stdlib, "fn main(): i64 { return 0; }\nvar r = main();\nsys_exit_group(r);\n")
        source = sum(os.path.getsize(f"{d}/lib/{x}") for x in os.listdir(f"{d}/lib")) / 1e6
        r = subprocess.run(["cyrius", "build", *([flag] if flag else [])], cwd=d, capture_output=True, text=True)
        said = r.stdout + r.stderr
        if r.returncode:
            why = [x for x in said.splitlines() if "error" in x]
            return name + f"REFUSED, source {source:.1f} MB: {why[0][:200] if why else 'no message'}"
        lost = sorted(set(re.findall(r"undefined function '(\w+)'", said)))
        return name + f"fits, source {source:.1f} MB" + (f", but nobody defines {' '.join(lost)}" if lost else "")


def names():
    seen = {}
    for library, bundle in bundles(ALL):
        text = re.sub(r"#[^\n]*", " ", show(library, f"dist/{bundle}.cyr"))
        for n in set(re.findall(r"^(?:public |private )?(?:fn|struct|enum|const|var|union)\s+([A-Za-z_]\w*)", text, re.M)):
            seen.setdefault(n, []).append(bundle)
    return [f"{n}: {', '.join(v)}" for n, v in sorted(seen.items()) if len(v) > 1]


if __name__ == "__main__":
    args = sys.argv[1:]
    if args == ["--names"]:
        print("\n".join(names()) or "none")
        sys.exit()
    if args == ["--targets"]:
        jobs = [([f], x) for f in FEATURES for x in TARGETS[1:]]
    elif args == ["--all"]:
        jobs = [(ALL, x) for x in TARGETS[:2]] + [([f for f in ALL if f != "guard"], "--win")]
    else:
        jobs = [(a.split(","), "") for a in args] or [([f], "") for f in FEATURES]
    unknown = [f for fs, _ in jobs for f in fs if f not in FEATURES]
    if unknown:
        sys.exit(f"no such feature: {', '.join(unknown)}")
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        for line in pool.map(fit, jobs):
            print(line, flush=True)
