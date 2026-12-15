# Common build settings for the driver and independent mutation replays.
source "$LANE_ROOT/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch" CLANG_MODULE_CACHE_PATH="$LANE_ROOT/scratch/clang"
# Some lld releases cannot read the macOS 27 TAPI files. Discover the
# older SDK beside the CLT default, independently of the active Xcode.
if [ -z "${SDKROOT:-}" ] && command -v pkgutil >/dev/null; then
    default_sdk=$(pkgutil --files com.apple.pkg.CLTools_macOS_SDK | grep -m1 '/SDKs/MacOSX.sdk$' || true)
    if [ -n "$default_sdk" ]; then
        sdk="/${default_sdk%/*}/MacOSX26.sdk"
        if [ -d "$sdk" ]; then export SDKROOT="$sdk"; fi
    fi
fi
