# Common build settings for the driver and independent mutation replays.
if [ -n "${LANE_ROOT:-}" ]; then
    source "$LANE_ROOT/lane-env.sh"
    : "${RUST_TREE:=$LANE_ROOT/rust}" "${SCHEMA_SCRATCH:=$LANE_ROOT/scratch}"
else
    : "${RUST_TREE:=$EXACT3_BASE}"
    if [ -z "${SCHEMA_SCRATCH:-}" ]; then
        SCHEMA_SCRATCH=$(mktemp -d -t schema.XXXXXXXX)
    fi
fi
mkdir -p "$SCHEMA_SCRATCH"
export RUST_TREE SCHEMA_SCRATCH
export TMPDIR="$SCHEMA_SCRATCH" CLANG_MODULE_CACHE_PATH="$SCHEMA_SCRATCH/clang"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$SCHEMA_SCRATCH/target}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$SCHEMA_SCRATCH/laser-cache}"
# Some lld releases cannot read the macOS 27 TAPI files. Discover the
# older SDK beside the CLT default, independently of the active Xcode.
if [ -z "${SDKROOT:-}" ] && command -v pkgutil >/dev/null; then
    default_sdk=$(pkgutil --files com.apple.pkg.CLTools_macOS_SDK | grep -m1 '/SDKs/MacOSX.sdk$' || true)
    if [ -n "$default_sdk" ]; then
        sdk="/${default_sdk%/*}/MacOSX26.sdk"
        if [ -d "$sdk" ]; then export SDKROOT="$sdk"; fi
    fi
fi
