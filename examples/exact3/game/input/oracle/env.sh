# The caller supplies tool paths and writable build directories.
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}"
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export D="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export W="$CARGO_TARGET_DIR/input-check"
mkdir -p "$W/bin"
export TMPDIR="$W"
if [[ -n ${RUST_TREE:-} ]]; then
    export R="$(cd "$RUST_TREE" && pwd)/game"
else
    unset R
fi
cd "$D"
# The Rust toolchain supplies lld for SDK and Wasm linking. A K-only
# build can use installed LLVM tools without a Rust toolchain.
if command -v rustc >/dev/null && [[ -n ${R:-} ]]; then
    linkers=$(cd "$R" && echo "$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld")
    export PATH="$linkers:$PATH"
    if [[ -x "$linkers/wasm-ld" ]]; then
        ln -sf "$linkers/wasm-ld" "$W/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
    fi
fi
export PATH="$W/bin:$PATH"
compiler_pin() {
    echo "${K_PIN:-${LASER_PIN:?set K_PIN or LASER_PIN}}"
}
compile_oracle() (
    cd "$R"
    rustc --edition=2021 -O -C overflow-checks=yes @"$W/release-args" -L "$W" "$@"
)
stock_artifacts() (
    cd "$R"
    local profile=$1
    shift
    cargo build --offline --locked -p exact-game-input --message-format=json "$@" > "$W/$profile.jsonl"
    python3 "$D/oracle/artifacts.py" "$W/$profile.jsonl" exact_game_core exact_game_data exact_game_input > "$W/$profile-args"
)
