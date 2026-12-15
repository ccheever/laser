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
if [ -z "${SDKROOT:-}" ] && [ "$(uname -s)" = Darwin ]; then
    sdk=$(python3 -B oracle/sdk.py)
    if [ -n "$sdk" ]; then export SDKROOT="$sdk"; fi
fi
