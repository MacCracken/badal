#!/usr/bin/env bash
# bench-history.sh — runs tests/speed.bcyr, appends each bench's least window to docs/bench-history.csv, and writes the table of
# docs/benchmarks-rust-v-cyrius.md: the crate's last run beside the least of ours under the same label.
#
#   bash scripts/bench-history.sh [label]
#
# A line is the date, the commit, the label, the bench and its nanoseconds a call. The crate's are in rust-old/bench-history.csv.
set -euo pipefail
cd "$(dirname "$0")/.."
FILE=docs/bench-history.csv
REV=$(git rev-parse --short HEAD 2> /dev/null || echo unknown)
git diff --quiet HEAD 2> /dev/null || REV="$REV-dirty"
[ -f "$FILE" ] || echo "date,commit,label,bench,ns" > "$FILE"
mkdir -p build
CYRIUS_DCE=1 cyrius bench > build/bench.log 2>&1 || { tail -20 build/bench.log; exit 1; }
python3 -I -B - "$(date -u +%Y-%m-%dT%H:%M:%SZ),$REV,${1:-}" "$FILE" << 'PY'
import re
import sys

unit = {"ns": 1, "us": 1e3, "ms": 1e6, "s": 1e9}
rows = []
for line in open("build/bench.log", encoding="utf-8"):
    m = re.match(r"\s+([\w/]+): .*\(min=([\d.]+)(ns|us|ms|s) ", line)
    if m:
        rows.append(f"{sys.argv[1]},{m[1]},{float(m[2]) * unit[m[3]]:.0f}\n")
if len(rows) < 50:
    sys.exit(f"bench-history: only {len(rows)} benches in build/bench.log")
with open(sys.argv[2], "a", encoding="utf-8") as f:
    f.writelines(rows)
print(f"bench-history: {len(rows)} benches added to {sys.argv[2]}")


def shown(ns):
    if ns is None:
        return "—"
    if ns < 1:
        return "< 1 ns"
    return f"{ns:.0f} ns" if ns < 1e3 else f"{ns / 1e3:.3g} µs" if ns < 1e6 else f"{ns / 1e6:.3g} ms"


rust, ours = {}, {}
for line in open("rust-old/bench-history.csv", encoding="utf-8"):
    m = re.match(r"test (\S+)\s+\.\.\. bench:\s+([\d,.]+) ns/iter", line)
    if line.startswith("#"):
        rust = {}
    elif m:
        rust[m[1]] = float(m[2].replace(",", ""))
label = sys.argv[1].split(",")[2]
for line in open(sys.argv[2], encoding="utf-8"):
    _, _, of, name, ns = line.rstrip("\n").split(",")
    if of == label and name != "floor":
        ours[name] = min(float(ns), ours.get(name, float("inf")))
page = "docs/benchmarks-rust-v-cyrius.md"
text = open(page, encoding="utf-8").read()
head = text[:text.index("| Bench |")]
table = "".join(f"| {k} | {shown(rust.get(k))} | {shown(v)} |\n" for k, v in ours.items())
open(page, "w", encoding="utf-8").write(head + "| Bench | 1.1.1 | 2.0.0 |\n|---|---:|---:|\n" + table)
PY
