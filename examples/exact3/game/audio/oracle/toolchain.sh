mkdir -p "$S/bin"
export GA_CLANG="${GA_CLANG:-$(command -v clang)}"
# Upstream Clang can look for a versioned linker. Rustup also ships wasm-ld.
linker=$(command -v wasm-ld || true)
if [[ -z $linker ]]; then
  host=$(rustc -vV | sed -n 's/^host: //p')
  linker="$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld/wasm-ld"
fi
[[ -x "$linker" ]] || { echo 'wasm-ld not found' >&2; exit 1; }
major=$("$GA_CLANG" --version | sed -n '1s/.*clang version \([0-9]*\).*/\1/p')
ln -sf "$linker" "$S/bin/wasm-ld"
if [[ -n "$major" ]]; then ln -sf wasm-ld "$S/bin/wasm-ld-$major"; fi
export PATH="$PWD/oracle:$S/bin:$PATH"
