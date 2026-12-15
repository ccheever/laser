# The stock side keeps the original lexer bodies.
python3 -B "$src/oracle/skip.py"
rustc --edition 2024 -O -C panic=abort --crate-name syntax_ffi --crate-type rlib skip.rs -L "$here" -l static=syntax -o libskip.rlib
for which in original installed; do
    mkdir "paired_$which"
    from="$RUST_TREE/contract/syntax/src"
    if [[ $which == installed ]]; then from=work/contract/syntax/src; fi
    cp -R "$from" "paired_$which/lib"
    cp "$src/oracle/lex_observe.rs" "paired_$which/lib/lex_observe.rs"
    printf '\n/// Compare private and public observations.\npub mod lex_observe;\n' >>"paired_$which/lib/lib.rs"
    flags=(-L "$here")
    if [[ $which == installed ]]; then flags=(-L "$here" --extern "syntax_ffi=$here/libskip.rlib"); fi
    rustc --edition 2024 -O -C panic=abort --crate-name "$which" --crate-type rlib "paired_$which/lib/lib.rs" \
        --extern "exact_motion=$motion" "${deps[@]}" "${flags[@]}" -o "lib$which.rlib"
done
