# Use the same installed source and K archive as the integration tests.
(
    set -euo pipefail
    source "$src/oracle/compile.sh"
    rustc --edition 2024 -O -C panic=abort --crate-name installed --crate-type rlib \
        "$here/work/contract/syntax/src/lib.rs" --extern "exact_motion=$motion" \
        "${deps[@]}" -L "$here" --extern "syntax_ffi=$here/libsyntax_ffi.rlib" -o libinstalled.rlib
    rustc --edition 2024 -O -C panic=abort "$group_src/oracle/generated.rs" "${deps[@]}" \
        -L "$here" --extern "original=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" \
        --extern "installed=$here/libinstalled.rlib" -o generated
    ulimit -c 0
    ./generated 1000000
)
