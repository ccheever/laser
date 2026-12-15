# Debian Clang asks for a versioned driver. Use rustup's bundled linker
# when the installed toolchain lacks that name.
host=$(rustc -vV | sed -n 's/^host: //p')
major=$(clang -dumpversion | cut -d. -f1)
export PATH="$PATH:$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld"
if ! command -v "wasm-ld-$major" >/dev/null && command -v wasm-ld >/dev/null; then
    mkdir -p "$TMPDIR/bin"
    ln -sf "$(command -v wasm-ld)" "$TMPDIR/bin/wasm-ld-$major"
    export PATH="$TMPDIR/bin:$PATH"
fi
