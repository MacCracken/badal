#!/usr/bin/env bash
# bench-history.sh — runs tests/speed.bcyr and appends each bench's least window to docs/bench-history.csv.
#
#   bash scripts/bench-history.sh             # a run to compare with: adds its lines, with no label
#   bash scripts/bench-history.sh <label>     # the same, under a name: "2.0.0 before the change"
#   bash scripts/bench-history.sh X.Y.Z       # a run for release X.Y.Z, which is VERSION's. This alone writes the table of
#                                             # docs/benchmarks-rust-v-cyrius.md too: the crate's last run beside the least of ours under X.Y.Z
#
# A line is the date, the commit, the label, the bench and its nanoseconds a call. The crate's are in rust-old/bench-history.csv.
set -euo pipefail
cd "$(dirname "$0")/.."
FILE=docs/bench-history.csv
LABEL=${1:-}
[ $# -le 1 ] || { sed -n 2,9p "$0"; exit 2; }
[[ $LABEL != *[,\"$'\n\r']* ]] || { echo "bench-history: a label holds no comma, quote or line break"; exit 2; }
if [[ $LABEL =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] && [ "$LABEL" != "$(cat VERSION)" ]; then
    echo "bench-history: this is $(cat VERSION), not $LABEL"
    exit 2
fi
REV=$(git rev-parse --short HEAD 2> /dev/null || echo unknown)
git diff --quiet HEAD 2> /dev/null || REV="$REV-dirty"
[ -f "$FILE" ] || echo "date,commit,label,bench,ns" > "$FILE"
mkdir -p build
CYRIUS_DCE=1 cyrius bench > build/bench.log 2>&1 || { tail -20 build/bench.log; exit 1; }
python3 -I -B - "$(date -u +%Y-%m-%dT%H:%M:%SZ),$REV,$LABEL" "$FILE" << 'PY'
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
label = sys.argv[1].split(",")[2]
if not re.fullmatch(r"\d+\.\d+\.\d+", label):
    sys.exit(0)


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
for line in open(sys.argv[2], encoding="utf-8"):
    _, _, of, name, ns = line.rstrip("\n").split(",")
    if of == label and name != "floor":
        ours[name] = min(float(ns), ours.get(name, float("inf")))
page = "docs/benchmarks-rust-v-cyrius.md"
text = open(page, encoding="utf-8").read()
head = text[:text.index("| Bench |")]
last = re.search(r"\| Bench \| 1\.1\.1 \| (\S+) \|", text)[1]             # the version whose column this replaces, named in the title and the notes
head = head.replace(f"{last} in Cyrius", f"{label} in Cyrius").replace(f"- **{last}** is ", f"- **{label}** is ")
if f"- **{label}** is " not in head:
    sys.exit(f"bench-history: {page} does not say what the column {label} is")
table = "".join(f"| {k} | {shown(rust.get(k))} | {shown(v)} |\n" for k, v in ours.items())
open(page, "w", encoding="utf-8").write(head + f"| Bench | 1.1.1 | {label} |\n|---|---:|---:|\n" + table)
print(f"bench-history: {page} has the column {label}")
PY
