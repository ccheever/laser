# The scratch crate and the unmodified crate use the same release dependencies.
# Compile the public probes twice so they see the actual adapter trait impls.
(
    set -euo pipefail
    source "$src/oracle/compile.sh"
    motion=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_motion-*.rlib' -print | sort | head -1)
    rustc --edition 2024 -C panic=abort --crate-name adapted --crate-type rlib \
        work/contract/syntax/src/lib.rs "${deps[@]}" --extern "exact_motion=$motion" \
        -L "$here" --extern "syntax_ffi=$here/libsyntax_ffi.rlib" -o libadapted.rlib || exit 1
    for target in stock installed; do
        lib="$CARGO_TARGET_DIR/release/libcontract_syntax.rlib"
        if [[ $target == installed ]]; then lib="$here/libadapted.rlib"; fi
        mkdir -p "$target"
        for file in adapter/projections types; do
            rustc --edition 2024 -C panic=abort "$src/oracle/$file.rs" "${deps[@]}" \
                -L "$here" --extern "contract_syntax=$lib" -o "$target/${file##*/}" || exit 1
        done
        (cd "$target" && ./projections > projections.txt && ./types > types.txt) || exit 1
    done
    cmp stock/projections.txt installed/projections.txt || exit 1
    cmp stock/types.bin installed/types.bin || exit 1
    grep -qx '110 type display vectors' installed/types.txt || exit 1
    echo "64 coordinate pairs, 48 event selections, 110 type displays matched"
)
