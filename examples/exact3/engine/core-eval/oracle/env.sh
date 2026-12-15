: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_TARGET_DIR="$(realpath -m "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath -m "$LASER_CACHE_DIR")"
export S="$CARGO_TARGET_DIR/ce-check/work"
mkdir -p "$S/bin" "$S/out"
if [[ -n ${RUST_TREE:-} ]]; then
  export R="$(realpath "$RUST_TREE")/engine/core-eval"
  ln -sfn "$(realpath "$RUST_TREE")" "$S/../rust"
fi
export TMPDIR="$S"
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
ln -sf "$(command -v wasm-ld)" "$S/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$S/bin:$PATH"
