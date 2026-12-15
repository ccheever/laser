#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR/ost" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export S="$CARGO_TARGET_DIR/ost"
if [[ ${1:-} == mutant ]]; then
    S=$(mktemp -d "$CARGO_TARGET_DIR/ost/mutant.XXXXXX")
    trap 'rm -rf "$S"' EXIT
fi
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
case ${1:-all} in
    k|mutant) unset RUST_TREE ;;
    *) : "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}"
       RUST_TREE=$(cd "$RUST_TREE" && pwd)
       export RUST_TREE ;;
esac
# Resolve environment-supplied tools before entering the crate.
for tool in LASER LASER_LEAN_CHECK; do
    path=$(command -v "${!tool}")
    export "$tool=$(cd "$(dirname "$path")" && pwd)/$(basename "$path")"
done
# Respect an explicit SDK. Older lld versions may need the prior CLT SDK.
if command -v pkgutil >/dev/null && [[ -z ${SDKROOT:-} && ${1:-} != mutant ]]; then
    receipt=com.apple.pkg.CLTools_SDK_macOS_LMOS
    sdk=$(pkgutil --files "$receipt" 2>/dev/null | awk '/[.]sdk$/ && !seen++ {print}' || true)
    if [[ -n $sdk ]]; then
        volume=$(pkgutil --pkg-info "$receipt" | awk '/^volume:/ {print $2}')
        if [[ -d $volume$sdk ]]; then export SDKROOT="$volume$sdk"; fi
    fi
fi
if ! command -v wasm-ld >/dev/null; then
    host=$(rustc -vV | awk '/^host: / {print $2}')
    export PATH="$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld:$PATH"
fi
mkdir -p "$S/bin"
ln -sf "$(command -v wasm-ld)" "$S/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$S/bin:$PATH"
cd "$(dirname "$0")"
python3 oracle/run.py "$@"
if [[ ${1:-all} == all ]]; then
    export OST_LIB="$S"
    python3 oracle/extra.py
fi
