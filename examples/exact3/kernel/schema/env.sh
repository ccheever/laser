# Sourced from the crate root. Subprocesses inherit the toolchain and
# caches, including when the checkout and target paths contain spaces.
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}"
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
export R="${RUST_TREE:-}" S="$CARGO_TARGET_DIR/exact-schema-k"
export TMPDIR="$S"
mkdir -p "$S/bin" "$S/native" "$LASER_CACHE_DIR"
if [[ "${SC_DRIVER_DIR:-}" != "$S/bin" ]]; then
  export SC_REAL_CLANG="$(command -v clang)" SC_DRIVER_DIR="$S/bin"
  if [[ $(uname) == Darwin ]]; then
    ln -sf "$(command -v llvm-ar)" "$S/bin/ar"
  fi
  cat > "$S/bin/clang" <<'DRIVER'
#!/usr/bin/env bash
args=()
for arg in "$@"; do
  if [[ $OSTYPE == darwin* && $arg == -fuse-ld=lld ]]; then continue; fi
  args+=("$arg")
done
exec "$SC_REAL_CLANG" "${args[@]}" -ffp-contract=off
DRIVER
  chmod +x "$S/bin/clang"
  export PATH="$S/bin:$PATH"
fi
sc_deps=()
for folder in "$CARGO_TARGET_DIR"/release/build/exact-num/*/out; do
  sc_deps+=(-L "$folder")
done

sc_check_header() {
  printf '#include "schema.h"\n' | clang -std=c11 -fsyntax-only -x c -I "$S/native" -
  echo "C11 header passed"
}
