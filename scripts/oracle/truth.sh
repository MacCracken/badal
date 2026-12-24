#!/usr/bin/env bash
# truth.sh — the two gates of ADR 002: every function within 1 ulp of the exact result, and the same bits on every target.
#
#   bash scripts/oracle/truth.sh [--rows N] [--seed N] [--only text] [--targets elf,aarch64,pe] [--wide 60]
#   CASES=file bash scripts/oracle/truth.sh …              # rows of your own, in the form of scripts/oracle/cases.txt
#   (--wide N draws half of the arguments from 1e-N to 1eN, of N up to the 270 that the limit holds for; --judge no only compares the
#   targets' bits, for a run whose x86_64 answers another run judges, from the same seed)
#
#   bash scripts/oracle/truth.sh --golden write|check       # tests/golden/truth.tsv, the exact answers that tests/truth.tcyr replays
#
# The truth (MPFR) draws the arguments, the library answers them on each target, and the truth judges the x86_64 answers; the other
# targets' answers must be the same file. The last line is the verdict, and is printed only when both hold. Without --only, a public
# function that no truth judges is refused too. Everything is written under build/truth/.
set -euo pipefail
cd "$(dirname "$0")/../.."
ROWS=2000 SEED=1 ONLY="" TARGETS=elf GOLDEN="" JUDGE=yes WIDE=()
BITS=()
CASES=${CASES:-scripts/oracle/cases.txt}
while [ $# -gt 0 ]; do
    case $1 in
        --rows) ROWS=$2 ;;
        --seed) SEED=$2 ;;
        --only) ONLY=$2 ;;
        --targets) TARGETS=$2 ;;
        --golden) GOLDEN=$2 ;;
        --judge) JUDGE=$2 ;;
        --wide) WIDE=(--wide "$2") BITS=(--bits 4000) ;;
        *) sed -n 2,13p "$0"; exit 2 ;;
    esac
    shift 2
done
OUT=build/truth
mkdir -p "$OUT"
# What a build was made of, kept beside it: the sources' bytes and the compiler. Their times would pass a file put back from elsewhere.
of() { { $1; sha256sum "${@:2}"; } 2>&1 | sha256sum; } # of <what tells the compiler's version> <file...>
made=$(of 'g++ --version' scripts/oracle/truth*.cpp scripts/oracle/*.hpp)
if [ ! -x "$OUT/truth" ] || [ "$made" != "$(cat "$OUT/truth.of" 2> /dev/null)" ]; then
    rm -f "$OUT/truth" "$OUT"/truth*.o                    # a truth that does not build must not leave the last one to judge
    parts=()
    for f in scripts/oracle/truth*.cpp; do
        g++ -O1 -std=c++20 -Wall -Wextra -c -o "$OUT/$(basename "$f" .cpp).o" "$f" & parts+=($!)
    done
    for p in "${parts[@]}"; do wait "$p"; done
    g++ -pthread -o "$OUT/truth" "$OUT"/truth*.o -lmpfr -lgmp
    echo "$made" > "$OUT/truth.of"
fi
if [ -n "$GOLDEN" ]; then # few rows, drawn from a seed of their own, and the cases that a document names
    "$OUT/truth" gen 2026 20 "$OUT/golden.bin" --cases $CASES
    "$OUT/truth" golden "$OUT/golden.bin" "$OUT/truth.tsv"
    if [ "$GOLDEN" = write ]; then cp "$OUT/truth.tsv" tests/golden/truth.tsv; fi
    cmp "$OUT/truth.tsv" tests/golden/truth.tsv && echo "golden: tests/golden/truth.tsv is what the truth gives"
    exit
fi
if [ -z "$ONLY" ]; then # what is not a number, or hands on a field of a record that a truth reads, is the suites' to test
    none='_(init|drop|clone|eq|name|to_json|from_json)$|^badal_error_(set|display)$|^badal_cloud_type_produces_precipitation$'
    none="$none|^badal_cloud_field_layer$|^badal_atmospheric_state_(temperature_k|pressure_pa|humidity_percent|altitude_m|density|temperature_celsius)$"
    asked=$(sed -nE 's/^ *add\("([^"]+)".*/\1/p' tests/functions.cyr | sort)
    judged=$("$OUT/truth" names | sort)
    lost=$(comm -23 <(sed -nE 's/^fn (badal_[a-z0-9_]+)\(.*/\1/p' src/*.cyr | grep -vE "$none" | sort) <(echo "$asked"))
    lost="$lost $(comm -3 <(echo "$asked") <(echo "$judged") | tr -d '\t')"
    [ -z "${lost// /}" ] || { echo "truth.sh: not both in tests/functions.cyr and in truth*.cpp:" $lost; exit 1; }
fi
"$OUT/truth" gen "$SEED" "$ROWS" "$OUT/arguments.bin" --only "$ONLY" --cases $CASES "${WIDE[@]}"
one() { # one <target> : build the runner if what it is made of has changed, and run it in a folder of its own
    local t=$1 flag="" run="" made
    case $t in
        elf) ;;
        aarch64) flag=--aarch64 run=qemu-aarch64 ;;
        pe) flag=--win run=wine ;;
        *) echo "truth.sh: no target $t"; return 2 ;;
    esac
    mkdir -p "$OUT/$t"
    made=$(of 'cyrius version' scripts/oracle/run.cyr tests/functions.cyr tests/library.cyr src/*.cyr lib/* cyrius.cyml cyrius.lock)
    if [ ! -e "$OUT/$t/run" ] || [ "$made" != "$(cat "$OUT/$t/run.of" 2> /dev/null)" ]; then
        rm -f "$OUT/$t/run"
        cyrius build --locked $flag scripts/oracle/run.cyr "$OUT/$t/run" > "$OUT/$t/build.log" 2>&1 || { cat "$OUT/$t/build.log"; return 1; }
        if grep -i "warning" "$OUT/$t/build.log"; then echo "truth.sh: $t built with warnings"; rm -f "$OUT/$t/run"; return 1; fi
        echo "$made" > "$OUT/$t/run.of"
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
bad=0
said="not judged"
if [ "$JUDGE" != no ]; then
    "$OUT/truth" check "$OUT/arguments.bin" "$OUT/$first/answers.bin" --wrong "$OUT/wrong.tsv" "${BITS[@]}" || bad=1
    said="within the limit"
fi
n=0
for t in ${TARGETS//,/ }; do
    n=$((n + 1))
    cmp "$OUT/$first/answers.bin" "$OUT/$t/answers.bin" || { echo "bits: $t's answers are not $first's"; bad=1; }
done
[ "$bad" = 0 ] || exit 1
echo "bits: one answer on $n targets, $said"
