#!/usr/bin/env python3
"""Checks the links between the documents: the file is there, in this repository, and so is the heading, if one is named.

A link to a file of another repository has to be a web address: a path beside this folder leads nowhere on GitHub or in CI.
rust-old/ and lib/ are left out."""
import glob, os, re, sys

os.chdir(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def prose(path):
    """A document without its blocks of code."""
    with open(path) as f:
        return re.sub(r"(?ms)^```.*?^```", "", f.read())


def anchors(path):
    """The names that GitHub gives the headings of a document."""
    out = set()
    for h in re.findall(r"(?m)^#+ (.+)$", prose(path)):
        h = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", h).replace("`", "").replace("*", "").strip().lower()
        name = "".join(c for c in h if c.isalnum() or c in " -_").replace(" ", "-")
        n = 0
        while (name + f"-{n}" if n else name) in out:
            n += 1
        out.add(name + f"-{n}" if n else name)
    return out


bad, links, files = [], 0, glob.glob("*.md") + glob.glob("docs/**/*.md", recursive=True)
for file in files:
    for target in re.findall(r"\]\(([^)\s]+)\)", prose(file)):
        if re.match(r"[a-z]+:", target):
            continue
        links += 1
        path, _, heading = target.partition("#")
        path = os.path.normpath(os.path.join(os.path.dirname(file), path)) if path else file
        if path.startswith(".."):
            bad.append(f"{file}: {target} is outside of this repository")
        elif not os.path.exists(path):
            bad.append(f"{file}: there is no {target}")
        elif heading and path.endswith(".md") and heading not in anchors(path):
            bad.append(f"{file}: {path} has no heading #{heading}")
print("\n".join(bad + [f"{len(files)} documents, {links} links, {len(bad)} bad"]))
sys.exit(bool(bad))
