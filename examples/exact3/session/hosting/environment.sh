# Toolchain and build paths come from the calling checkout.
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
if [[ -n "${SES_INDEX_PIN:-}" && "$K_PIN" != "$SES_INDEX_PIN" ]]; then
    echo "Compiler changed during the session check. Rerun on the new pin." >&2
    exit 1
fi
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    session_scratch=$(mktemp -d)
    trap 'rm -rf -- "$session_scratch"' EXIT
    export CARGO_TARGET_DIR="$session_scratch/target"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
