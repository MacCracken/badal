#!/usr/bin/env bash
# version-bump.sh — sets the version: VERSION, which cyrius.cyml reads; the bundles, whose heads name it; and the documents that name the
# current tag. scripts/doc_links.py knows the places, and fails while one names another version.
#
#   bash scripts/version-bump.sh 2.0.0
#
# When a step fails or the script is stopped, every file is put back as it was.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ ${1:-} =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { sed -n 2,7p "$0"; exit 2; }
grep -q "^## \[${1//./\\.}\]" CHANGELOG.md || { echo "version-bump: CHANGELOG.md has no section [$1]"; exit 1; }
command -v cyrius > /dev/null || { echo "version-bump: cyrius is not on PATH; nothing is changed"; exit 1; }
mkdir -p build
kept=$(mktemp -d)
cp --parents -r VERSION dist README.md docs "$kept"
finished=
end() {
    local rc=$?
    if [ -z "$finished" ]; then
        rm -f .distchk*.cyr dist/.check-*                # what a bundle check that was stopped leaves
        cp -r "$kept/." . || { echo "version-bump: not finished, and not all is put back: the files as they were are in $kept"; exit 1; }
        echo "version-bump: not finished; every file is as it was"
    fi
    rm -r "$kept"
    exit $rc
}
trap end EXIT
trap 'exit 1' HUP INT TERM

echo "$1" > VERSION
python3 -I -B scripts/doc_links.py --set "$1"
cyrius distlib --all > /dev/null 2>&1 || true            # it exits 1: a bridge does not compile without the core
cyrius distlib --check > build/version-bump.log 2>&1 || { tail -20 build/version-bump.log; exit 1; }
grep -E 'current|STALE|checked' build/version-bump.log   # the rest of the log: what the bridges take from the core
[ "$(grep -lxF "# Version: $1" dist/*.cyr | wc -l)" = "$(find dist -name '*.cyr' | wc -l)" ] || { echo "version-bump: a bundle names another version"; exit 1; }
finished=1
