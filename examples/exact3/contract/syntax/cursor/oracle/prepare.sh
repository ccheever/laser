# Make grammar-event inputs visible in a scratch copy. Link the original
# release rlib separately to answer all public queries.
cd "$RUST_TREE"
cargo build --offline --locked --release -p contract-syntax
source "$src/oracle/compile.sh"
cp -R contract/syntax/src "$here/lib"
cat "$group_src/oracle/expose.rs" >> "$here/lib/lib.rs"
motion=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_motion-*.rlib' -print | sort | head -1)
rustc --edition 2024 -O -C panic=abort --crate-name cs_capture --crate-type rlib \
    "$here/lib/lib.rs" --extern "exact_motion=$motion" "${deps[@]}" -o "$here/libcs_capture.rlib"
rustc --edition 2024 -O -C panic=abort "$group_src/oracle/vectors.rs" "${deps[@]}" \
    --extern "contract_syntax=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" \
    --extern "cs_capture=$here/libcs_capture.rlib" -o "$here/trees"
cd "$here"
./trees | tee vectors.log
