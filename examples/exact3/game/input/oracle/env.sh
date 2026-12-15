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
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$W/bin/ar"
fi
export PATH="$W/bin:$PATH"
compiler_pin() {
    if [[ -n ${KPORT:-} && -f "$KPORT/compiler-pin" ]]; then
        cat "$KPORT/compiler-pin"
    else
        echo "${COMPILER_PIN:-dc92ac9bdf9c69cb80b57c2959c232341494323a}"
    fi
}
export EXACT3_PIN="${EXACT3_PIN:-fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f}"
if [[ -n ${KPORT:-} && -f "$KPORT/exact3-pin" ]]; then
    EXACT3_PIN=$(cat "$KPORT/exact3-pin")
fi
compile_oracle() (
    cd "$R"
    local dirs=() lib
    while read -r lib; do dirs+=(-L "dependency=$lib"); done < <(find "$CARGO_TARGET_DIR/release" -type d \( -name out -o -name deps \))
    for name in input core data; do
        lib=$(find "$CARGO_TARGET_DIR/release" -name "libexact_game_$name-*.rlib" -print -quit)
        dirs+=(--extern "exact_game_$name=$lib")
    done
    rustc --edition=2021 -O -C overflow-checks=yes "${dirs[@]}" -L "$W" "$@"
)
