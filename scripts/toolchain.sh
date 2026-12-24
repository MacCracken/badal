#!/usr/bin/env bash
# toolchain.sh — installs the Cyrius that cyrius.cyml pins, for CI. The release's tarball, with its installer in it, must have the sum in
# scripts/toolchain.sha256, so a commit of this repository fixes every byte that runs. Only cyrius.cyml names the version.
#
#   bash scripts/toolchain.sh          # into $CYRIUS_HOME, or ~/.cyrius
#   bash scripts/toolchain.sh --pin    # after a change of the pin: writes the new release's sum, from its SHA256SUMS, whose signature
#                                      # the cyrsign on PATH verifies first
set -euo pipefail
cd "$(dirname "$0")/.."
SUMS=scripts/toolchain.sha256
KEY=adbde6b11ccf8d86dc760387fa7f4dfbe3942fa318e459fb6e62d1536e254008       # keys/cyrius-release.ed25519.pub of the toolchain's repository
VERSION=$(sed -n 's/^cyrius = "\([0-9.]*\)"$/\1/p' cyrius.cyml)
[ -n "$VERSION" ] || { echo "toolchain.sh: cyrius.cyml pins no toolchain"; exit 1; }
NAME=cyrius-$VERSION-x86_64-linux
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
# To a file first: what is cut short on the way is never run.
fetch() { curl -sSfL --retry 3 -o "$work/$1" "https://github.com/MacCracken/cyrius/releases/download/$VERSION/$1"; }

case ${1:-} in
    --pin)
        fetch SHA256SUMS
        fetch SHA256SUMS.sig
        echo "$KEY" > "$work/key"
        cyrsign verify "$work/SHA256SUMS" "$work/SHA256SUMS.sig" "$work/key"
        grep "  $NAME.tar.gz\$" "$work/SHA256SUMS" > "$work/sum"
        cp "$work/sum" "$SUMS"
        cat "$SUMS"
        ;;
    "")
        grep -q "  $NAME.tar.gz\$" "$SUMS" || { echo "toolchain.sh: $SUMS has no sum for $VERSION: run it with --pin"; exit 1; }
        fetch "$NAME.tar.gz"
        (cd "$work" && sha256sum --check --strict -) < "$SUMS"
        tar xzf "$work/$NAME.tar.gz" -C "$work" "$NAME/install.sh"
        CYRIUS_VERSION=$VERSION CYRIUS_INSTALL_TARBALL="$work/$NAME.tar.gz" sh "$work/$NAME/install.sh"
        "${CYRIUS_HOME:-$HOME/.cyrius}/bin/cyrius" version | grep -x "cyrius $VERSION"
        ;;
    *) sed -n 2,8p "$0"; exit 2 ;;
esac
