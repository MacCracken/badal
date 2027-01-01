#!/usr/bin/env bash
# suites.sh — the test suites on one target or more, several at once.
#
#   bash scripts/suites.sh [elf] [bounds] [aarch64] [pe] [logging]       # elf alone when nothing is named
#
# A target passes when each suite on it exits 0 and prints a clean summary, built without a warning, and says what the elf run
# says. Logs are in build/suites/. `cyrius test` runs the same suites on x86_64, one after the other. The last line, `suites: all
# passed`, is printed only when nothing failed.
#
# A suite that does not end is stopped after 240 s of its own processor time, which what else the host is doing cannot use up, or half an hour.
set -u
cd "$(dirname "$0")/.." || exit 2
OUT=$PWD/build/suites
export WINEDEBUG=-all
[ $# -gt 0 ] || set -- elf
# Every suite and the number of assertions it holds: one that is gone or cut short fails, and so does one that is not named here. One that has
# grown fails until its new number is here, or what it gained could go again unseen.
declare -A HOLDS=([air]=229 [atmosphere]=177 [bits]=4 [bodies]=182 [clouds]=196 [coupling]=202 [flush]=6 [foundation]=76 [integration]=17 [lift]=84 [logging]=41 [moist]=110 [records]=457
    [sky]=282 [soorat]=82 [sun]=195 [surface]=60 [thermal]=154 [truth]=4 [upper]=273 [wide]=17)
AT_ONCE=$(($(nproc) / 2 > 1 ? $(nproc) / 2 : 1))         # the host is shared
one() { # one <target> <suite> : what it printed is in <target>/<suite>.out, the refusal, if any, in .bad
    local t=$1 s=$2 dir flag=() how=()
    case $t in
        elf) ;;
        bounds) flag=(--bounds) ;;
        logging) flag=(-D BADAL_LOGGING) ;;
        aarch64) flag=(--aarch64) how=(qemu-aarch64) ;;
        pe) flag=(--win) how=(wine) ;;
    esac
    dir=$OUT/$t/$s
    mkdir -p "$dir"
    if ! cyrius build --locked "${flag[@]}" "tests/$s.tcyr" "$dir/run" > "$dir.build" 2>&1; then
        echo "does not build: $(grep -m1 error "$dir.build")" > "$dir.bad"
    elif grep -qi 'warning' "$dir.build"; then
        echo "builds with a warning: $(grep -m1 -i warning "$dir.build")" > "$dir.bad"
    else
        (cd "$dir" && ln -sfn ../../../../tests tests && ulimit -c 0 -t 240 && timeout 1800 "${how[@]}" ./run > out 2> err < /dev/null)
        local rc=$?
        cat "$dir/out" "$dir/err" 2> /dev/null | tr -d '\r' > "$dir.out"
        if [ $rc -ne 0 ]; then echo "exit $rc: $(grep -m1 FAIL "$dir.out")" > "$dir.bad"
        elif ! grep -qE '^[1-9][0-9]* passed, 0 failed \([1-9][0-9]* total\)$' "$dir.out"; then echo "no clean summary" > "$dir.bad"; fi
    fi
}
count() { sed -nE 's/^([1-9][0-9]*) passed, 0 failed .*/\1/p' "$OUT/$1/$2.out"; }          # its summary's, wherever what went to stderr stands
for t in "$@"; do
    case $t in elf | bounds | logging | aarch64 | pe) ;; *) sed -n 2,8p "$0"; exit 2 ;; esac
    rm -rf "${OUT:?}/$t"
    mkdir -p "$OUT/$t"
done
bad=0
suites=$(printf '%s\n' "${!HOLDS[@]}" | LC_ALL=C sort)
for f in tests/*.tcyr; do
    f=$(basename "$f" .tcyr)
    [ -n "${HOLDS[$f]:-}" ] || { echo "FAIL $f: tests/$f.tcyr is not named in scripts/suites.sh"; bad=1; }
done
for t in "$@"; do
    for s in $suites; do
        while [ "$(jobs -rp | wc -l)" -ge "$AT_ONCE" ]; do wait -n; done
        one "$t" "$s" &
    done
done
wait
for t in "$@"; do
    n=0
    asserts=0
    for s in $suites; do
        if [ -s "$OUT/$t/$s.bad" ]; then
            echo "FAIL $t $s: $(cat "$OUT/$t/$s.bad")"
            bad=$((bad + 1))
        elif [ ! -s "$OUT/$t/$s.out" ]; then                                       # its job was stopped
            echo "FAIL $t $s: it left no output"
            bad=$((bad + 1))
        elif [ "$(count "$t" "$s")" != "${HOLDS[$s]}" ]; then
            echo "FAIL $t $s: $(count "$t" "$s") assertions, and scripts/suites.sh says ${HOLDS[$s]}"
            bad=$((bad + 1))
        elif [ -f "$OUT/elf/$s.out" ] && ! cmp -s "$OUT/elf/$s.out" "$OUT/$t/$s.out"; then
            echo "FAIL $t $s: its output is not elf's"
            bad=$((bad + 1))
        else
            n=$((n + 1))
            asserts=$((asserts + $(count "$t" "$s")))
        fi
    done
    echo "suites: $t: $n passed of $(echo "$suites" | wc -l), $asserts assertions"
done
[ "$bad" -eq 0 ] || exit 1
echo "suites: all passed"
