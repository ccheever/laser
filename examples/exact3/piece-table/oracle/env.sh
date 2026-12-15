if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
set -eu
export TMPDIR="$CARGO_TARGET_DIR/tmp"
s="$TMPDIR/$(basename "$PWD")"
mkdir -p "$s/bin"
compiler_commit() {
    if [ -r "${KPORT:-.}/compiler-pin" ]; then
        cat "$KPORT/compiler-pin"
    elif [ -n "${LASER_COMMIT:-}" ]; then
        echo "$LASER_COMMIT"
    else
        git -C "$(dirname "$LASER")" rev-parse HEAD
    fi
}
# Select the SDK's native linker on macOS. LLVM clang drives Wasm.
if [ "$(uname)" = Darwin ]; then
    export NATIVE_SDK=$(xcrun --show-sdk-path) NATIVE_CC=$(xcrun --find clang) NATIVE_LD=$(xcrun --find ld)
    export WASM_CC=${WASM_CC:-$(dirname "$(command -v llvm-ar)")/clang}
    cat > "$s/bin/clang" <<'END'
#!/bin/bash
if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
case "$*" in
  *wasm32*) exec "$WASM_CC" "$@" ;;
  *) exec "$NATIVE_CC" -isysroot "$NATIVE_SDK" "${@/-fuse-ld=lld/-fuse-ld=$NATIVE_LD}" ;;
esac
END
    chmod +x "$s/bin/clang"
    ln -sf "$(command -v llvm-ar)" "$s/bin/ar"
    export PATH="$s/bin:$PATH"
fi
