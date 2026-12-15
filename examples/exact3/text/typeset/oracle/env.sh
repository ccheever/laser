# Called once by check.sh. All generated files stay under the build root.
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
d="$CARGO_TARGET_DIR/exact3-$1"
# The reduced workspaces have different sources with the same Cargo package IDs.
export CARGO_TARGET_DIR="$d/target"
export d src="$PWD" TMPDIR="$d/tmp" K_ABI="$d/abi"
mkdir -p "$d/bin" "$TMPDIR" "$K_ABI"
if [ "$(uname)" = Darwin ]; then
    ln -sf "$(command -v llvm-ar)" "$d/bin/ar"
    # Keep sanitizer flags and use the SDK linker on Apple Silicon.
    cat > "$d/bin/clang" <<'SCRIPT'
#!/bin/bash
args=()
for arg in "$@"; do
    if [[ "$arg" != -fuse-ld=lld ]]; then args+=("$arg"); fi
done
exec xcrun --sdk macosx clang -ffp-contract=off "${args[@]}"
SCRIPT
    chmod +x "$d/bin/clang"
    export PATH="$d/bin:$PATH"
fi
