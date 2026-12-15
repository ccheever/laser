# Sourced from the crate root by the lead and engine runners.
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${RUST_TREE:-} ]]; then
    if [[ -n ${LANE_ROOT:-} ]]; then
        export RUST_TREE="$LANE_ROOT/rust"
    else
        export RUST_TREE="${EXACT3_BASE:?set RUST_TREE to the pinned Exact3 checkout}"
    fi
fi
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d "${TMPDIR:-/tmp}/core-engine.XXXXXXXX")
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_PROFILE_RELEASE_LTO=false
export PYTHONOPTIMIZE=0
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
