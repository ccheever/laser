: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
ce_path() {
  python3 -c 'import sys,pathlib; print(pathlib.Path(sys.argv[1]).resolve())' "$1"
}
export CARGO_TARGET_DIR="$(ce_path "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(ce_path "$LASER_CACHE_DIR")"
export S="$CARGO_TARGET_DIR/ce-check/work"
mkdir -p "$S/bin" "$S/out"
if [[ -n ${RUST_TREE:-} ]]; then
  export R="$(ce_path "$RUST_TREE")/engine/core-eval"
  ln -sfn "$(ce_path "$RUST_TREE")" "$S/../rust"
fi
export TMPDIR="$S"
# Rust distributes linker drivers in the sysroot on Linux and Darwin.
ce_linkers="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld"
export PATH="$ce_linkers:$PATH"
if command -v wasm-ld >/dev/null; then
  ln -sf "$(command -v wasm-ld)" "$S/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
fi
export PATH="$S/bin:$PATH"
