# The caller supplies the pinned tools, offline Cargo cache and source tree.
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export K_PIN="${K_PIN:-${LASER_PIN:?missing compiler pin}}"
if [[ -n "${SES_INDEX_PIN:-}" && "$K_PIN" != "$SES_INDEX_PIN" ]]; then
    echo "Compiler changed during the session check. Rerun on the new pin." >&2
    exit 1
fi
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)/target"
    echo "Transport output in $CARGO_TARGET_DIR"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_PROFILE_RELEASE_LTO=false
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
