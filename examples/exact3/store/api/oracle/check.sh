# Sourced from the selected crate.
mode=$1
common="$X/store/api/oracle"
: "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export RUST_TEST_THREADS=3 PYTHONDONTWRITEBYTECODE=1
if [ "$mode" != k ]; then
    : "${RUST_TREE:?set RUST_TREE to the Exact3 checkout}"
    : "${K_PIN:?}" "${EXACT3_PIN:?}"
    RUST_TREE=$(cd "$RUST_TREE" && pwd)
fi
S="$CARGO_TARGET_DIR/exact3-$id"
mkdir -p "$S"
# Each isolated workspace produces the same four rlib basenames. Keep
# concurrent checks from replacing one another's archives during rustc.
export CARGO_TARGET_DIR="$S/cargo" TMPDIR="$S"
cd "$S"
# Older ld64.lld cannot read the arm64e.x1 stubs in SDK 27. Look for
# a compatible installed CLT SDK through the package receipt. Explicit
# SDK settings always win.
if [ "$(uname)" = Darwin ] && [ -z "${SDKROOT:-}" ] && command -v pkgutil >/dev/null; then
    receipt=com.apple.pkg.CLTools_macOS_SDK
    volume=$(pkgutil --pkg-info "$receipt" 2>/dev/null | awk '/^volume: / {print $2}' || true)
    sdk_dir=$(pkgutil --files "$receipt" 2>/dev/null | awk '/CommandLineTools\/SDKs$/ {print}' || true)
    if [ -n "$volume" ] && [ -n "$sdk_dir" ]; then
        for sdk in "$volume$sdk_dir"/MacOSX26.*.sdk; do
            if [ -d "$sdk" ]; then
                export SDKROOT="$sdk" MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-26.0}"
            fi
        done
    fi
fi
export S X dir id common mode
timed() { python3 "$common/limit.py" "$@"; }
stage() { timed 600 bash -eu -o pipefail "$1"; }
source "$common/run.sh"
if [ "$id" = gdur ]; then
    stage "$dir/oracle/names.sh" | tee "$id-names.log"
fi
stage "$dir/oracle/adapter/run.sh" 2>&1 | tee "$id-integration.log"
timed 30 python3 "$common/evidence.py" "$id" "$dir" "$wasm"
echo "Evidence written to $S/evidence.json"
if [ "$mode" = bench ]; then timed 600 python3 "$common/time.py" "$id"; fi
