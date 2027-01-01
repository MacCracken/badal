#!/usr/bin/env bash
# gates.sh — everything that must hold before a release. CI runs it in three jobs, one for each target.
#
#   bash scripts/gates.sh                        # all of it: needs g++, MPFR, python3, qemu-aarch64 and wine; logs in build/gates/
#   bash scripts/gates.sh [elf] [aarch64] [pe]   # the part of the targets named; only aarch64 needs qemu, and only pe wine
#   GATES_SEED=n bash scripts/gates.sh …         # the truth's rows drawn from n, not from a seed of each run's own
#
# - elf's part is what one target settles: the truth's verdict, what is generated, the bundles, hygiene, benches, fuzzing, coverage. The
#   part of another target is that its bits are elf's, so elf runs there too, and its answers are judged in elf's part, from the same seed.
# - The lock is checked first: a build fills lib/, so a later check would pass a lib/ that a build had repaired.
# - It verifies and never repairs: a stale generated file or bundle fails, and stays as it was.
# - A step passes when it exits 0 and prints its verdict; an exit status alone could be that of nothing done.
# - Steps that only read run side by side. Benches and fuzzing run alone.
# - Nothing is staged, and nothing is written outside build/. scripts/oracle/conflicts.py runs the frozen Rust crate; where cargo or its
#   dependencies are missing that one step is skipped, by name.
set -u
cd "$(dirname "$0")/.." || exit 2
[ $# -gt 0 ] || set -- elf aarch64 pe
JUDGE=no                                                 # whether elf's own part is asked for
TARGETS=(elf)                                            # what the others' bits are compared with, so it is always there
for t in "$@"; do
    case $t in elf) JUDGE=yes ;; aarch64 | pe) TARGETS+=("$t") ;; *) sed -n 2,15p "$0"; exit 2 ;; esac
done
ASKED=$*
SEED=${GATES_SEED:-$((RANDOM + 1))}
OUT=build/gates
rm -rf "$OUT"
mkdir -p "$OUT"
export WINEDEBUG=-all CYRIUS_DCE=1
ulimit -c 0                                              # a crash under qemu would leave a core of 270 MB
PY="python3 -I -B"
FAILED=()
SKIPPED=()
NAMES=()
T0=$(date +%s)
TOOLS=(g++ python3)
case " ${TARGETS[*]} " in *" aarch64 "*) TOOLS+=(qemu-aarch64) ;; esac
case " ${TARGETS[*]} " in *" pe "*) TOOLS+=(wine) ;; esac
for tool in "${TOOLS[@]}"; do
    command -v "$tool" > /dev/null || { echo "gates.sh: $tool is required"; exit 2; }
done

step() { # step <name> <pattern of its verdict> <command...> : in $OUT/<name>.log, with its status and seconds in .rc
    local name=$1 pattern=$2 start rc
    shift 2
    start=$(date +%s)
    "$@" > "$OUT/$name.log" 2>&1 < /dev/null
    rc=$?
    if [ $rc -eq 0 ] && ! tr -d '\r' < "$OUT/$name.log" | grep -qE "$pattern"; then rc="0 without a verdict"; fi
    echo "$(($(date +%s) - start)) $rc" > "$OUT/$name.rc"
}
run() { NAMES+=("$1"); step "$@"; }                      # alone
beside() { NAMES+=("$1"); step "$@" & }                  # with the others until join
join() { # report what has run
    local name seconds rc
    wait
    for name in "${NAMES[@]}"; do
        seconds=0 rc="unknown: it was stopped"
        [ ! -s "$OUT/$name.rc" ] || read -r seconds rc < "$OUT/$name.rc"
        if [ "$rc" = 0 ]; then
            printf 'ok   %-18s %4d s  %s\n' "$name" "$seconds" "$(tr -d '\r' < "$OUT/$name.log" | grep -vE '^note|^ +note|^$' | tail -1 | cut -c1-120)"
        else
            printf 'FAIL %-18s %4d s  exit %s\n' "$name" "$seconds" "$rc"
            tail -12 "$OUT/$name.log" | sed 's/^/     | /'
            FAILED+=("$name")
        fi
    done
    NAMES=()
}
library() { { find lib -type f | LC_ALL=C sort; echo cyrius.lock; } | xargs sha256sum | sha256sum; }
staged() { git diff --cached 2> /dev/null | sha256sum; }

echo "gates: badal $(cat VERSION) at $(git rev-parse --short HEAD 2> /dev/null), $(cyrius version 2>&1 | head -1), for $ASKED, from seed $SEED"
LIB=$(library)
STAGED=$(staged)
run lock 'are exactly what the tags resolve' cyrius deps --locked --features thermo,fluids        # ushma and pravash too
join
[ ${#FAILED[@]} -eq 0 ] || { echo "gates: stopped: lib/ or cyrius.lock is not what the manifest resolves to"; exit 1; }

# ── what is generated, and the truth ────────────────────────────────────────────────────────────────────────────────
if [ $JUDGE = yes ]; then
    beside constants '^constants: ' $PY scripts/oracle/constants.py --check
    beside rust-tests '^rust tests: .* 0 problems$' $PY scripts/rust_tests.py
    beside doc-links '^doc links: .* 0 broken$' $PY scripts/doc_links.py
    run golden '^golden: .* is what the truth gives$' bash scripts/oracle/truth.sh --golden check
    join
fi
# The ranges that weather has, then all the sizes that no product of a formula takes out of the limit's reach, then all it holds for.
VERDICT="^bits: one answer on ${#TARGETS[@]} targets, $([ $JUDGE = yes ] && echo 'within the limit' || echo 'not judged')\$"
for range in "weather --rows 2000 --seed $SEED" "wide --rows 2000 --seed $((SEED + 1)) --wide 60" "widest --rows 500 --seed $((SEED + 2)) --wide 270"; do
    # shellcheck disable=SC2086
    set -- $range
    name=$1
    shift
    run "truth-$name" "$VERDICT" bash scripts/oracle/truth.sh --targets "$(IFS=,; echo "${TARGETS[*]}")" --judge $JUDGE "$@"
    echo "truth: $*, $(grep -E '^truth: .* (judged|written)' "$OUT/truth-$name.log" | tail -1)"
    grep ' WRONG ' "$OUT/truth-$name.log"                 # the call that is past the limit
done
join
if [ $JUDGE = yes ]; then
    if command -v cargo > /dev/null && (cd scripts/oracle/crate && cargo build --offline --release --target-dir ../../../build/crate) > "$OUT/crate.log" 2>&1; then
        run conflicts '^conflicts: .* is what' $PY scripts/oracle/conflicts.py check
        join
    else
        SKIPPED+=("conflicts: the frozen crate does not build here ($(tail -1 "$OUT/crate.log" 2> /dev/null))")
    fi
fi

# ── the bundles, as a program takes them ────────────────────────────────────────────────────────────────────────────
if [ $JUDGE = yes ]; then
    run build 'OK \(' cyrius build src/main.cyr build/badal
    run bundles '3 bundle\(s\) checked' cyrius distlib --check
    join
    if grep -q 'STALE' "$OUT/bundles.log"; then FAILED+=("bundles: stale"); grep STALE "$OUT/bundles.log"; fi
fi
consumer() { # consumer <target> <program> <define...> : builds it without a warning and runs it
    local target=$1 program=$2 at how=() flag=()
    shift 2
    case $target in aarch64) flag=(--aarch64) how=(qemu-aarch64) ;; pe) flag=(--win) how=(wine) ;; esac
    at=$OUT/$(basename "$program" .cyr)-$target$#
    cyrius build --locked "${flag[@]}" "$@" "$program" "$at" > "$at.build" 2>&1 || { cat "$at.build"; return 1; }
    if grep -i 'warning' "$at.build"; then return 1; fi
    BADAL_LOG=warn,badal=debug "${how[@]}" "$at" > "$at.out" 2> "$at.err"          # to a file: wine loses output to a pipe
    local rc=$?
    tr -d '\r' < "$at.out"
    return $rc
}
for t in "${TARGETS[@]}"; do
    beside "basic-$t" '^Lapse' consumer $t docs/examples/basic.cyr
    beside "sun-$t" '^sunset ' consumer $t docs/examples/sun.cyr
    beside "ground-$t" '^  2   23' consumer $t docs/examples/ground.cyr
    beside "flood-$t" ' mm at the foot$' consumer $t docs/examples/flood.cyr
    beside "clouds-$t" ' /km without a noise$' consumer $t docs/examples/clouds.cyr
    beside "bundles-$t" '^badal.s bundles: ' consumer $t tests/bundles.cyr
    beside "bundles-log-$t" '^badal.s bundles: ' consumer $t tests/bundles.cyr -D BADAL_LOGGING
done
join
for t in "${TARGETS[@]}"; do
    for example in basic sun ground flood clouds; do
        diff "$OUT/$example-$t.log" docs/examples/$example.expected || FAILED+=("$example-$t: not docs/examples/$example.expected")
    done
    diff "$OUT/bundles-elf.log" "$OUT/bundles-$t.log" || FAILED+=("bundles-$t: not elf's")
    diff "$OUT/bundles-elf.log" "$OUT/bundles-log-$t.log" || FAILED+=("bundles-log-$t: the events change an answer")
done

# ── the suites, and the sources ─────────────────────────────────────────────────────────────────────────────────────
SUITES=("${TARGETS[@]}")
[ $JUDGE = no ] || SUITES+=(bounds logging)
run suites '^suites: all passed$' bash scripts/suites.sh "${SUITES[@]}"
grep '^suites' "$OUT/suites.log"
if [ $JUDGE = yes ]; then
    beside hygiene '^hygiene: .* 0 failures$' bash scripts/hygiene.sh
    beside test "^$(find tests -name '*.tcyr' | wc -l) passed, 0 failed\$" cyrius test
    join
    run bench '=== 1 passed, 0 failed ===' cyrius bench
    run fuzz '=== 1 passed, 0 failed ===' cyrius fuzz --poison=ab --bounds
    run coverage 'gate OK: 100% executed' cyrius coverage --exec --min 100
fi
join

[ "$LIB" = "$(library)" ] || FAILED+=("lib/ or cyrius.lock changed during the run")
[ "$STAGED" = "$(staged)" ] || FAILED+=("the run changed what is staged")
for s in "${SKIPPED[@]+"${SKIPPED[@]}"}"; do echo "SKIPPED $s"; done
if [ ${#FAILED[@]} -gt 0 ]; then
    printf 'FAILED %s\n' "${FAILED[@]}"
    exit 1
fi
echo "gates: all passed for $ASKED in $(($(date +%s) - T0)) s"
