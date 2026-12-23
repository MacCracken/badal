#!/usr/bin/env python3
"""doc_links.py: every relative link in the documentation names a file that exists, and every badal_*, Badal* or BADAL_* name that the
README, the guides and the architecture notes use is one that src/ has.

    python3 -I -B scripts/doc_links.py
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
files = sorted([*ROOT.glob("*.md"), *(ROOT / "docs").rglob("*.md")])
bad, links, names = [], 0, set()
has = set(re.findall(r"\w+", "\n".join(p.read_text(encoding="utf-8") for p in (ROOT / "src").glob("*.cyr")))) | {"BADAL_LOG", "BADAL_LOGGING"}
for f in files:
    text = f.read_text(encoding="utf-8")
    where = f.relative_to(ROOT)
    for target in re.findall(r"\]\(([^)#\s]+)(?:#[^)]*)?\)", text):
        if re.match(r"[a-z]+:|\.\./\.\./security/", target):         # another site, or a page of the repository's host
            continue
        links += 1
        if not (f.parent / target).exists():
            bad.append(f"{where}: no file {target}")
    if f.name == "README.md" and f.parent == ROOT or f.parent.name in ("guides", "architecture"):
        for name in set(re.findall(r"\b(?:badal_|Badal(?=[A-Z])|BADAL_)\w+(?![\w*])", text)):
            names.add(name)
            if name not in has:
                bad.append(f"{where}: {name} is no name of the library")
for line in bad:
    print("  " + line)
print(f"doc links: {links} links in {len(files)} files, {len(names)} names, {len(bad)} broken")
sys.exit(bool(bad) or not links)
