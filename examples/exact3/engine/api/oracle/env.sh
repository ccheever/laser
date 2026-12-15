# Paths come from the caller. No Rust input is needed for the standalone K build.
# Bare rustc consumers need native objects on Mach-O too.
export CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export EA_BUILD="$CARGO_TARGET_DIR/engine-api-check${EA_RUN:+-$EA_RUN}"
mkdir -p "$EA_BUILD"
export TMPDIR="$EA_BUILD" PYTHONDONTWRITEBYTECODE=1
if [[ -n ${RUST_TREE:-} ]]; then
    export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
fi
export LASER_WASM_CC="${LASER_WASM_CC:-$(command -v clang)}"
s="$EA_BUILD"
