"""Every test of badal 1.1.1, the crate, is carried by a suite here, and none is left out silently.

    python3 -I -B scripts/rust_tests.py          # the gate: each `#[test]` and each bench of rust-old/ is named once by a suite

A suite names the crate's tests that a function of its carries, and a bench its twins, in comments:

    # rust <file of the crate>: <test>, <test>, ...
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
    for f in sorted((ROOT / "tests").glob("*.?cyr")):
        for file, names in re.findall(r"^\s*# rust (\S+): (.+)$", f.read_text(), re.M):
            for name in names.split(", "):
                have[f"{file}: {name}"] += 1
    problems = [f"{t} has no counterpart" for t in want if t not in have and t not in NOT_CARRIED]
    problems += [f"{t} is named and is not in the crate" for t in have if t not in want]
    problems += [f"{t} is named {n} times" for t, n in have.items() if n > want[t] > 0]
    for p in problems:
        print("rust tests:", p)
    print(f"rust tests: {sum(want.values())} tests and benches of the crate, {len(NOT_CARRIED)} not carried, {len(problems)} problems")
    return 1 if problems else 0


sys.exit(main())
