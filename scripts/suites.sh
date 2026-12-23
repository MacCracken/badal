#!/usr/bin/env bash
# suites.sh — the test suites on one target or more, several at once.
#
#   bash scripts/suites.sh [elf] [bounds] [aarch64] [pe] [logging]       # elf alone when nothing is named
#
# A target passes when each suite on it exits 0 and prints a clean summary, built without a warning, and says what the elf run
# says. Logs are in build/suites/. `cyrius test` runs the same suites on x86_64, one after the other.
#
# A suite that does not end is stopped after 240 s of its own processor time, which what else the host is doing cannot use up, or half an hour.
set -u
cd "$(dirname "$0")/.." || exit 2
OUT=$PWD/build/suites
export WINEDEBUG=-all
[ $# -gt 0 ] || set -- elf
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
for t in "$@"; do
    case $t in elf | bounds | logging | aarch64 | pe) ;; *) sed -n 2,7p "$0"; exit 2 ;; esac
    rm -rf "${OUT:?}/$t"
    mkdir -p "$OUT/$t"
done
suites=$(cd tests && ls ./*.tcyr | sed 's#^\./##; s#\.tcyr$##')
for t in "$@"; do
    for s in $suites; do
        while [ "$(jobs -rp | wc -l)" -ge "$AT_ONCE" ]; do wait -n; done
        one "$t" "$s" &
    done
done
wait
bad=0
for t in "$@"; do
    n=0
    asserts=0
    for s in $suites; do
        if [ -s "$OUT/$t/$s.bad" ]; then
            echo "FAIL $t $s: $(cat "$OUT/$t/$s.bad")"
            bad=$((bad + 1))
        elif [ -f "$OUT/elf/$s.out" ] && ! cmp -s "$OUT/elf/$s.out" "$OUT/$t/$s.out"; then
            echo "FAIL $t $s: its output is not elf's"
            bad=$((bad + 1))
        else
            n=$((n + 1))
            asserts=$((asserts + $(tail -1 "$OUT/$t/$s.out" | cut -d' ' -f1)))
        fi
    done
    echo "suites: $t: $n passed of $(echo "$suites" | wc -l), $asserts assertions"
done
[ "$bad" -eq 0 ]
