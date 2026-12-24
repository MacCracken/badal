"""Every test of badal 1.1.1, the crate, is carried by a suite here, and none is left out silently.

    python3 -I -B scripts/rust_tests.py          # the gate: each `#[test]` and each bench of rust-old/ is named once by a suite

A suite names the crate's tests that a function of its carries, and a bench its twins, in comments:

    # rust <file of the crate>: <test>, <test>, ...

The function under the comments has to be called, and to hold an assertion for each test that they name, or each bench by its name.
"""
import re
import sys
from collections import Counter
from pathlib import Path

# What is not carried, and why.
NOT_CARRIED = {
    "src/error.rs: hisab_error_converts": "no solver of hisab's is called, so none of its errors is met (ADR 005)",
}
ROOT = Path(__file__).resolve().parent.parent
RUST = ROOT / "rust-old"


def functions(path):
    """The functions of a file: the comment lines above each, its name and its body."""
    out, comments, lines = [], [], iter(path.read_text().splitlines())
    for line in lines:
        if line.startswith("#"):
            comments.append(line)
            continue
        if line.startswith("fn "):
            body = [line]
            while not body[-1].endswith("}") or body[-1].startswith(" "):
                body.append(next(lines))
            out.append((comments, re.match(r"fn (\w+)", line)[1], "\n".join(body)))
        comments = []
    return out


def calls(body, names):
    """How many calls of the names a function's body holds."""
    return sum(word in names for word in re.findall(r"(\w+)\(", body)[1:])


def main():
    if not RUST.is_dir():
        print("rust tests: SKIP, rust-old/ is not here")
        return 0
    want = Counter()
    for f in sorted([*RUST.glob("src/**/*.rs"), *RUST.glob("tests/*.rs")]):
        for name in re.findall(r"#\[test\]\s*(?:#\[[^\]]*\]\s*)*fn (\w+)", f.read_text()):
            want[f"{f.relative_to(RUST)}: {name}"] += 1
    for name in re.findall(r'bench_function\(\s*"([^"]+)"', (RUST / "benches/benchmarks.rs").read_text()):
        want[f"benches/benchmarks.rs: {name}"] += 1
    have = Counter()
    problems = []
    suites = {f: functions(f) for f in sorted((ROOT / "tests").glob("*.?cyr"))}
    asserting = set()  # assert.cyr's, and what calls one of these
    for _ in range(4):
        for _, name, body in [f for g in [functions(ROOT / "tests/check.cyr"), *suites.values()] for f in g]:
            if calls(body, asserting) or re.search(r"\bassert\w*\(", body):
                asserting.add(name)
    for path, held in suites.items():
        text = path.read_text()
        for comments, name, body in held:
            names = [f"{m[1]}: {t}" for m in (re.match(r"# rust (\S+): (.+)$", c) for c in comments) if m for t in m[2].split(", ")]
            have.update(names)
            if path.suffix == ".bcyr":
                problems += [f"{path.name}: {name} does not run {t}" for t in names if f'"{t.split(": ")[1]}"' not in body]
            elif names and (n := calls(body, asserting) + len(re.findall(r"\bassert\w*\(", body))) < len(names):
                problems.append(f"{path.name}: {name} is under the names of {len(names)} tests and holds {n} assertions")
            if names and len(re.findall(rf"\b{name}\(", text)) < 2:
                problems.append(f"{path.name}: {name} is not called")
        if len(re.findall(r"^\s*# rust ", text, re.M)) != sum(c.startswith("# rust ") for comments, _, _ in held for c in comments):
            problems.append(f"{path.name}: a `# rust` comment stands above no function")
    problems += [f"{t} has no counterpart" for t in want if t not in have and t not in NOT_CARRIED]
    problems += [f"{t} is named and is not in the crate" for t in have if t not in want]
    problems += [f"{t} is named {n} times" for t, n in have.items() if n > want[t] > 0]
    for p in problems:
        print("rust tests:", p)
    print(f"rust tests: {sum(want.values())} tests and benches of the crate, {len(NOT_CARRIED)} not carried, {len(problems)} problems")
    return 1 if problems else 0


sys.exit(main())
