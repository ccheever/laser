# Used by both entry points. A coordinator checkout can supply just the
# toolchain environment and the reference tree.
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
else
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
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
