# Common setup for callers that already selected their compiler and output trees.
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"
export S="$CARGO_TARGET_DIR/operation-check" TMPDIR="$CARGO_TARGET_DIR/operation-check"
mkdir -p "$S" "$LASER_CACHE_DIR"
if [ "$(uname -s)" = Darwin ]; then
    # Keep the SDK and native linker matched even if Homebrew LLVM is first.
    export SDKROOT="${SDKROOT:-$(xcrun --sdk macosx --show-sdk-path)}"
    mkdir -p "$S/native"
    ln -sf "$(xcrun --sdk macosx --find clang)" "$S/native/clang"
    export PATH="$S/native:$PATH"
fi
