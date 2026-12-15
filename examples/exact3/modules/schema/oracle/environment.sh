# Available to both check.sh and the standalone mutation runner.
: "${LASER:?set LASER to the pinned compiler}"
if [ -z "${SCHEMA_SCRATCH:-}" ]; then
    SCHEMA_SCRATCH=$(python3 -B -c 'import tempfile; print(tempfile.mkdtemp(prefix="schema."))')
fi
mkdir -p "$SCHEMA_SCRATCH"
SCHEMA_SCRATCH=$(cd "$SCHEMA_SCRATCH" && pwd -P)
export SCHEMA_SCRATCH TMPDIR="$SCHEMA_SCRATCH"
export CLANG_MODULE_CACHE_PATH="$SCHEMA_SCRATCH/clang"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$SCHEMA_SCRATCH/target}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$SCHEMA_SCRATCH/laser-cache}"
if [ "$(uname -s)" = Darwin ] && [ -z "${SCHEMA_SDK_PROBED:-}" ]; then
    # A third-party clang can inject a different sysroot and ASan runtime.
    # Select the Apple driver without changing the user's toolchain.
    if command -v xcrun >/dev/null; then
        apple_clang=$(xcrun --find clang 2>/dev/null || true)
        if [ -x "$apple_clang" ]; then
            export PATH="$(dirname "$apple_clang"):$PATH"
        fi
    fi
    sdk=$(python3 -B oracle/sdk.py)
    if [ -n "$sdk" ]; then export SDKROOT="$sdk"; fi
    export SCHEMA_SDK_PROBED=1
fi
