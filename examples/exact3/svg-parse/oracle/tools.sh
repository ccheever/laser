# Apple SDK stubs can be newer than ld64.lld's TAPI reader. Let Apple
# clang drive its own linker for native code. Leave Wasm flags intact.
if command -v xcrun >/dev/null; then
    mkdir -p "$D/bin"
    export SVG_CLANG="${SVG_CLANG:-$(command -v clang)}"
    cat >"$D/bin/clang" <<'SH'
#!/usr/bin/env bash
args=()
for x in "$@"; do
    if [[ $x != -fuse-ld=lld ]]; then args+=("$x"); fi
done
exec "$SVG_CLANG" "${args[@]}"
SH
    chmod +x "$D/bin/clang"
    ln -sf "$(command -v llvm-ar)" "$D/bin/ar"
    export PATH="$D/bin:$PATH"
fi
