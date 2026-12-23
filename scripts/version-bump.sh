#!/usr/bin/env bash
# version-bump.sh — sets the version: VERSION, which cyrius.cyml reads, and the bundles, whose heads name it.
#
#   bash scripts/version-bump.sh 2.0.0
set -euo pipefail
cd "$(dirname "$0")/.."
[[ ${1:-} =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { sed -n 2,4p "$0"; exit 2; }
grep -q "^## \[$1\]" CHANGELOG.md || { echo "version-bump: CHANGELOG.md has no section [$1]"; exit 1; }
echo "$1" > VERSION
cyrius distlib --all > /dev/null 2>&1 || true            # it exits 1: a bridge does not compile without the core
cyrius distlib --check | grep -E 'current|STALE|checked'
