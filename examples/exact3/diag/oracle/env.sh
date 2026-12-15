if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
set -eu
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    export CARGO_TARGET_DIR=$(mktemp -d)
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P)
export LASER_CACHE_DIR=${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}
export TMPDIR="$CARGO_TARGET_DIR/tmp"
s="$TMPDIR/$(basename "$PWD")"
mkdir -p "$s/bin"
compiler_commit() {
    printf '%s\n' "${K_PIN:-${LASER_PIN:?Set K_PIN or LASER_PIN to the compiler revision}}"
}
# Select the SDK's native linker on macOS. LLVM clang drives Wasm.
if [ "$(uname)" = Darwin ]; then
    export NATIVE_SDK=$(xcrun --show-sdk-path) NATIVE_CC=$(xcrun --find clang) NATIVE_LD=$(xcrun --find ld)
    export WASM_CC=${WASM_CC:-$(dirname "$(command -v llvm-ar)")/clang}
    cat > "$s/bin/clang" <<'END'
#!/usr/bin/env bash
if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
case "$*" in
  *wasm32*) exec "$WASM_CC" "$@" ;;
  *) exec "$NATIVE_CC" -isysroot "$NATIVE_SDK" "${@/-fuse-ld=lld/-fuse-ld=$NATIVE_LD}" ;;
esac
END
    chmod +x "$s/bin/clang"
    export PATH="$s/bin:$PATH"
fi
