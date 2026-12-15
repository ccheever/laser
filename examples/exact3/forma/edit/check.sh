#!/usr/bin/env bash
# Tools and trees come from the environment ($KPORT/env.sh): LASER,
# LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE
# (default EXACT3_BASE). Nothing here names a lane or a machine path.
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$CARGO_TARGET_DIR/forma-edit-tmp"
export CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
# macOS only: K links native tests with `clang -fuse-ld=lld`. LLD 21 cannot
# read the TAPI stubs of SDK 27, and a Homebrew clang config file can pin
# that SDK. Keep the first clang on PATH whose link and sanitizer run work;
# otherwise use the Xcode clang with the system linker. Linux is unchanged.
if [[ "$(uname -s)" == Darwin ]]; then
    links() {
        printf 'int main(void){return 0;}\n' >"$TMPDIR/link-$$.c"
        clang -fsanitize=address,undefined "$@" "$TMPDIR/link-$$.c" -o "$TMPDIR/link-$$" \
            >/dev/null 2>&1 && "$TMPDIR/link-$$" >/dev/null 2>&1
        local ok=$?
        rm -rf "$TMPDIR/link-$$" "$TMPDIR/link-$$.c" "$TMPDIR/link-$$.dSYM"
        return $ok
    }
    if ! links -fuse-ld=lld; then
        PATH="$(dirname "$(xcrun -f clang)"):$PATH"
        export SDKROOT="${SDKROOT:-$(xcrun --sdk macosx --show-sdk-path)}"
        export CCC_OVERRIDE_OPTIONS="#x-fuse-ld=lld"
        links -fuse-ld=lld || { echo "no working clang and linker for native K tests" >&2; exit 1; }
    fi
fi
export CLANG_USED="$(command -v clang) ${CCC_OVERRIDE_OPTIONS:-} ${SDKROOT:-}"
if [[ "${1:-}" == compile ]]; then exec python3 edit/oracle/standalone.py; fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE or EXACT3_BASE}}"
if [[ "${1:-}" == audit ]]; then shift; exec python3 edit/oracle/edit_audit.py "$@"; fi
exec python3 edit/oracle/check_edit.py "$@"
