#!/usr/bin/env python3
"""doc_links.py: every relative link in the documentation names a file that exists; every badal_*, Badal* or BADAL_* name that the
README, the guides and the architecture notes use is one that src/ has, and every call of theirs has as many arguments as the function
takes, a number with a point where that takes an f64 and one without where it does not; the version is VERSION's wherever a document names the current
one; and the workflows fetch, and are allowed, no more than they need.

    python3 -I -B scripts/doc_links.py
    python3 -I -B scripts/doc_links.py --set X.Y.Z      # for version-bump.sh: writes the version into those documents

A document names the current version by a `tag = "X.Y.Z"` that is not in another library's [deps.*], as the README's and the migration
guide's manifests have it, and docs/development/state.md by a line that starts with it in bold. The changelog, the ADRs and the audits
are of their time and are left alone.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NUMBER = r"\d+\.\d+\.\d+"
STATE = ROOT / "docs/development/state.md"
NAMING = [ROOT / "README.md", ROOT / "docs/guides/migration-2.0.md", STATE]          # these have to


def versions(f, new=None):
    """The versions that a document gives as badal's current one, each set to `new` if there is one; and the document's text."""
    found, lines, section = [], [], ""
    for line in f.read_text(encoding="utf-8").split("\n"):
        if m := re.match(r"\[(.*)\]$|```", line):
            section = m[1] or ""
        place = rf'(\btag = ")({NUMBER})(?=")' if section in ("", "deps.badal") else None
        if f == STATE and re.match(rf"\*\*{NUMBER}\*\*", line):
            place = rf"^(\*\*)({NUMBER})(?=\*\*)"
        if place:
            found += [m[2] for m in re.finditer(place, line)]
            line = re.sub(place, rf"\g<1>{new}", line) if new else line
        lines.append(line)
    return found, "\n".join(lines)


def documents():
    return sorted([*ROOT.glob("*.md"), *(ROOT / "docs").rglob("*.md")])


def current():
    return [f for f in documents() if f.name != "CHANGELOG.md" and f.parent.name not in ("adr", "audit")]


def workflows():
    """What is wrong with the workflows: a step that runs what a branch holds that day, a token that can write where it need not."""
    writes = 0
    for f in sorted((ROOT / ".github/workflows").glob("*.yml")):
        where = f.relative_to(ROOT)
        text = re.sub(r"(^|\s)#.*", "", f.read_text(encoding="utf-8"))
        joined = re.sub(r"\\\n\s*", " ", text)
        if re.search(r"/(main|master|HEAD)/|refs/heads/", text):
            yield f"{where}: takes a file from a branch"
        if re.search(r"\b(curl|wget)\b[^\n]*\|", joined):
            yield f"{where}: runs a download that may have failed or been cut short"
        for use in re.findall(r"uses: (\S+)", text):
            if not re.search(r"@[0-9a-f]{40}$", use) and not use.startswith("./"):
                yield f"{where}: {use} is not pinned to a commit"
        if text.count("actions/checkout@") != text.count("persist-credentials: false"):
            yield f"{where}: a checkout keeps its token"
        if not re.search(r"^permissions:\n  contents: read\n(?! )", text, re.M):
            yield f"{where}: its token is not read-only at the top"
        if re.search(r"cancel-in-progress: true", text):
            yield f"{where}: a push cancels the run of the commit before it"
        if len(re.findall(r"^    runs-on:", text, re.M)) != len(re.findall(r"^    timeout-minutes:", text, re.M)):
            yield f"{where}: a job has no time limit"
        writes += len(re.findall(r": write(-all)?\s*$", text, re.M))
    pin = re.search(r'^cyrius = "(.*)"', (ROOT / "cyrius.cyml").read_text(encoding="utf-8"), re.M)[1]
    if f"  cyrius-{pin}-x86_64-linux.tar.gz\n" not in (ROOT / "scripts/toolchain.sha256").read_text():
        yield f"scripts/toolchain.sha256: no sum of Cyrius {pin}, which cyrius.cyml pins"
    if writes != 1:
        yield f".github/workflows: {writes} permissions to write, not the release's one"


def arguments(text, i):
    """The arguments of the call whose bracket opens before text[i], or None where the text has no end of it."""
    depth, start, found = 0, i, []
    for j in range(i, min(len(text), i + 600)):
        if text[j] in "([":
            depth += 1
        elif text[j] in ")]" and depth:
            depth -= 1
        elif text[j] in "),;" and not depth:
            found.append(text[start:j].strip())
            start = j + 1
            if text[j] != ",":
                return [a for a in found if a] if text[j] == ")" else None
    return None


def calls(text, takes):
    """The calls in a document that the library would not take, or would take for another."""
    for m in re.finditer(r"\b(badal_\w+)\(", text):
        given, types = arguments(text, m.end()), takes.get(m[1])
        if given is None or types is None or "…" in "".join(given) or any(a.endswith("...") for a in given):
            continue
        if len(given) != len(types):
            yield f"{m[1]} takes {len(types)} arguments, not {len(given)}"
        for k, (a, real) in enumerate(zip(given, types), 1):
            if re.fullmatch(r"-?\d+(\.\d+)?", a) and ("." in a) != real:
                yield f"{m[1]}: {a} is no {'f64' if real else 'integer'}, argument {k}"


def put(new):
    texts = {f: versions(f, new) for f in current()}
    absent = [f.relative_to(ROOT) for f in NAMING if not texts[f][0]]
    if absent:
        sys.exit("doc links: no version to set in " + ", ".join(map(str, absent)))
    for f, (found, text) in texts.items():
        if found:
            f.write_text(text, encoding="utf-8")
            print(f"doc links: {f.relative_to(ROOT)} names {new}")
    return 0


def main():
    files = documents()
    version = (ROOT / "VERSION").read_text().strip()
    bad, links, names = list(workflows()), 0, set()
    has = set(re.findall(r"\w+", "\n".join(p.read_text(encoding="utf-8") for p in (ROOT / "src").glob("*.cyr")))) | {"BADAL_LOG", "BADAL_LOGGING"}
    takes = {}
    for p in (ROOT / "src").glob("*.cyr"):
        for m in re.finditer(r"^fn (badal_\w+)\(([^)]*)\)", p.read_text(encoding="utf-8"), re.M):
            takes[m[1]] = [bool(re.search(r": f64$", a.strip())) for a in m[2].split(",") if a.strip()]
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
            bad += [f"{where}: {what}" for what in calls(text, takes)]
    for f in current():
        found = versions(f)[0]
        bad += [f"{f.relative_to(ROOT)}: names {v} as the current version, which is {version}" for v in found if v != version]
        if f in NAMING and not found:
            bad.append(f"{f.relative_to(ROOT)}: names no current version")
    if not re.search(rf"^\| {re.escape(version.rpartition('.')[0])}\.x\s*\| Yes", (ROOT / "SECURITY.md").read_text(encoding="utf-8"), re.M):
        bad.append(f"SECURITY.md: does not support {version}")
    for line in bad:
        print("  " + line)
    print(f"doc links: {links} links in {len(files)} files, {len(names)} names, version {version}, {len(bad)} broken")
    return bool(bad) or not links


sys.exit(put(sys.argv[2]) if sys.argv[1:2] == ["--set"] and re.fullmatch(NUMBER, sys.argv[2]) else main())
