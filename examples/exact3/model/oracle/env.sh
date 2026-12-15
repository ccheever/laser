set -eu
: "${LASER:?set LASER to the compiler}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}"
: "${RUST_TREE:?set RUST_TREE to the Exact3 checkout}" "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)"
export S="$CARGO_TARGET_DIR/model-check" R="$RUST_TREE/model"
mkdir -p "$S"
export TMPDIR="$S"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# The newer macOS SDK contains an architecture the pinned linker cannot read.
if [[ -z "${SDKROOT:-}" ]] && command -v pkgutil >/dev/null; then
    pkg=com.apple.pkg.CLTools_SDK_macOS_LMOS
    volume=$(pkgutil --pkg-info "$pkg" 2>/dev/null | awk '/^volume: /{print $2}' || true)
    sdk=$(pkgutil --files "$pkg" 2>/dev/null | awk '/MacOSX26[.]5[.]sdk$/{print; exit}' || true)
    if [[ -n "$sdk" && -d "$volume$sdk" ]]; then export SDKROOT="$volume$sdk"; fi
fi
