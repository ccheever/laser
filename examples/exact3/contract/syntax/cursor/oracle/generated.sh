# Use the same installed source and K archive as the integration tests.
(
    set -euo pipefail
    source "$src/oracle/compile.sh"
    cp -R "$here/work/contract/syntax/src" session_copy
    cat "$group_src/oracle/session_probe.rs" >> session_copy/parser.rs
    cat "$group_src/oracle/edit_expose.rs" >> session_copy/migrate.rs
    rustc --edition 2024 -O -C panic=abort --crate-name installed --crate-type rlib \
        session_copy/lib.rs --extern "exact_motion=$motion" \
        "${deps[@]}" -L "$here" --extern "syntax_ffi=$here/libsyntax_ffi.rlib" -o libinstalled.rlib
    rustc --edition 2024 -O -C panic=abort "$group_src/oracle/generated.rs" "${deps[@]}" \
        -L "$here" --extern "original=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" \
        --extern "cs_capture=$here/libcs_capture.rlib" --extern "installed=$here/libinstalled.rlib" -o generated
    ulimit -c 0
    ./generated 1000000
)
