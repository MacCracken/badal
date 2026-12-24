#!/usr/bin/env bash
# hygiene.sh — every Cyrius file formatted and lint-clean, the library and its examples documented, the entry vetted, each bundle
# lint-clean and vetted, no suite that counts live blocks with the counting off, and `#must_use` over each public function that returns a
# number or a name: an f64, an f32, a string or several, or an i64 of arguments that it only reads. One line a refusal.
#
# `cyrius lint` exits 0 with warnings, so its warning lines are read, not only its status.
set -u
cd "$(dirname "$0")/.." || exit 2
OUT=build/hygiene
rm -rf "$OUT"
mkdir -p "$OUT"
one() { # one <file> <fmt|lint|doc|vet...> : a line for each thing refused
    local f=$1 out n
    shift
    for check in "$@"; do
        case $check in
            fmt) cyrius fmt --check "$f" > /dev/null 2>&1 || echo "FAIL fmt $f" ;;
            vet) cyrius vet "$f" > /dev/null 2>&1 || echo "FAIL vet $f" ;;
            doc)
                out=$(cyrius doc --check "$f" 2>&1)
                if [ $? -ne 0 ] || echo "$out" | grep -qE '[1-9][0-9]* undocumented'; then echo "FAIL doc $f: $(echo "$out" | tail -1)"; fi
                ;;
            lint)
                out=$(cyrius lint "$f" 2>&1)
                if [ $? -ne 0 ] || echo "$out" | grep -qE '^ +warn |: warning'; then
                    n=$(echo "$out" | grep -E '^ +warn |: warning|error' | head -3)
                    echo "FAIL lint $f: $n"
                fi
                ;;
        esac
    done
}
files=0
start() { # start <file> <checks...> : a few files at once
    while [ "$(jobs -rp | wc -l)" -ge 6 ]; do wait -n; done
    files=$((files + 1))
    one "$@" > "$OUT/$files" 2>&1 &
}
for f in src/*.cyr docs/examples/*.cyr; do start "$f" fmt lint doc; done
for f in tests/*.*cyr scripts/oracle/*.cyr; do start "$f" fmt lint; done
start src/main.cyr vet
for f in dist/*.cyr; do start "$f" lint vet; done
wait
for f in $(grep -l 'fl_live_count()' tests/*.tcyr tests/*.fcyr); do # 0 unless poison mode is on, which check.cyr's begin() sees to
    grep -qE 'fl_poison_enable\(\)|^ +begin\(\)' "$f" || echo "FAIL $f calls fl_live_count and never fl_poison_enable: it counts nothing" >> "$OUT/live"
done
awk '
    FNR == 1 { marked = 0; head = "" }
    /^#must_use$/ { marked = 1 }
    /^#/ { next }
    /^fn badal_/ { name = $2; sub(/\(.*/, "", name); at = FNR; head = " " }
    head != "" {
        head = head $0
        if (!/\{/) next
        if (!marked && (head ~ /\): *(f64|f32|cstring|\([^)]*\)) *\{/ || head ~ /\): *i64 *\{/ && head !~ /\*|out[,)]|\(\)/)) print "FAIL must_use " FILENAME ":" at ": " name " returns only its answer and is not #must_use"
        head = ""
    }
    { marked = 0 }' src/*.cyr > "$OUT/must_use"
cat "$OUT"/*
fails=$(cat "$OUT"/* | grep -c '^FAIL')
echo "hygiene: $files files and bundles: $fails failures"
[ "$fails" -eq 0 ]
