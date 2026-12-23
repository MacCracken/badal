#!/usr/bin/env bash
# truth.sh — the two gates of ADR 002: every function within 1 ulp of the exact result, and the same bits on every target.
#
#   bash scripts/oracle/truth.sh [--rows N] [--seed N] [--only text] [--targets elf,aarch64,pe] [--wide 60]
#   CASES=file bash scripts/oracle/truth.sh …              # rows of your own, in the form of scripts/oracle/cases.txt
#   (--wide N draws half of the arguments from 1e-N to 1eN, of N up to the 270 that the limit holds for)
#
#   bash scripts/oracle/truth.sh --golden write|check       # tests/golden/truth.tsv, the exact answers that tests/truth.tcyr replays
#
# The truth (MPFR) draws the arguments, the library answers them on each target, and the truth judges the x86_64 answers; the other
# targets' answers must be the same file. Everything is written under build/truth/.
set -euo pipefail
cd "$(dirname "$0")/../.."
ROWS=2000 SEED=1 ONLY="" TARGETS=elf GOLDEN="" WIDE=()
BITS=()
CASES=${CASES:-scripts/oracle/cases.txt}
while [ $# -gt 0 ]; do
    case $1 in
        --rows) ROWS=$2 ;;
        --seed) SEED=$2 ;;
        --only) ONLY=$2 ;;
        --targets) TARGETS=$2 ;;
        --golden) GOLDEN=$2 ;;
        --wide) WIDE=(--wide "$2") BITS=(--bits 4000) ;;
        *) sed -n 2,12p "$0"; exit 2 ;;
    esac
    shift 2
done
OUT=build/truth
mkdir -p "$OUT"
stale=0
for f in scripts/oracle/truth*.cpp scripts/oracle/*.hpp; do
    if [ ! -x "$OUT/truth" ] || [ "$f" -nt "$OUT/truth" ]; then stale=1; fi
done
if [ "$stale" = 1 ]; then
    rm -f "$OUT/truth" "$OUT"/truth*.o                    # a truth that does not build must not leave the last one to judge
    parts=()
    for f in scripts/oracle/truth*.cpp; do
        g++ -O1 -std=c++20 -Wall -Wextra -c -o "$OUT/$(basename "$f" .cpp).o" "$f" & parts+=($!)
    done
    for p in "${parts[@]}"; do wait "$p"; done
    g++ -pthread -o "$OUT/truth" "$OUT"/truth*.o -lmpfr -lgmp
fi
if [ -n "$GOLDEN" ]; then # few rows, drawn from a seed of their own, and the cases that a document names
    "$OUT/truth" gen 2026 20 "$OUT/golden.bin" --cases $CASES
    "$OUT/truth" golden "$OUT/golden.bin" "$OUT/truth.tsv"
    if [ "$GOLDEN" = write ]; then cp "$OUT/truth.tsv" tests/golden/truth.tsv; fi
    cmp "$OUT/truth.tsv" tests/golden/truth.tsv && echo "golden: tests/golden/truth.tsv is what the truth gives"
    exit
fi
"$OUT/truth" gen "$SEED" "$ROWS" "$OUT/arguments.bin" --only "$ONLY" --cases $CASES "${WIDE[@]}"
one() { # one <target> : build the runner if a source is newer than it, and run it in a folder of its own
    local t=$1 flag="" run="" f fresh=1
    case $t in
        elf) ;;
        aarch64) flag=--aarch64 run=qemu-aarch64 ;;
        pe) flag=--win run=wine ;;
        *) echo "truth.sh: no target $t"; return 2 ;;
    esac
    mkdir -p "$OUT/$t"
    for f in scripts/oracle/run.cyr tests/functions.cyr tests/library.cyr src/*.cyr cyrius.lock; do
        if [ ! -e "$OUT/$t/run" ] || [ "$f" -nt "$OUT/$t/run" ]; then fresh=0; fi
    done
    if [ $fresh = 0 ]; then
        rm -f "$OUT/$t/run"
        cyrius build --locked $flag scripts/oracle/run.cyr "$OUT/$t/run" > "$OUT/$t/build.log" 2>&1 || { cat "$OUT/$t/build.log"; return 1; }
        if grep -i "warning" "$OUT/$t/build.log"; then echo "truth.sh: $t built with warnings"; rm -f "$OUT/$t/run"; return 1; fi
    fi
    cp "$OUT/arguments.bin" "$OUT/$t/"
    rm -f "$OUT/$t/answers.bin"
    (cd "$OUT/$t" && ulimit -c 0 -t 300 && WINEDEBUG=-all timeout 1800 $run ./run > run.log 2>&1) || { cat "$OUT/$t/run.log"; echo "truth.sh: $t failed, or used 300 s of processor time"; return 1; }
    [ -s "$OUT/$t/answers.bin" ] || { echo "truth.sh: $t wrote no answers"; return 1; }
}
pids=()
for t in ${TARGETS//,/ }; do one "$t" & pids+=($!); done          # --locked builds only read lib/, so they run side by side
for p in "${pids[@]}"; do wait "$p"; done
first=${TARGETS%%,*}
"$OUT/truth" check "$OUT/arguments.bin" "$OUT/$first/answers.bin" --wrong "$OUT/wrong.tsv" "${BITS[@]}"
for t in ${TARGETS//,/ }; do
    [ "$t" = "$first" ] && continue
    cmp "$OUT/$first/answers.bin" "$OUT/$t/answers.bin" && echo "bits: $t gives $first's answers, bit for bit"
done
