python3 -B "$g/oracle/adapter/codec.py"
mkdir -p lib
cp -R "$RUST_TREE/contract/syntax/src/." lib/
cat "$g/oracle/expose.rs" >>lib/parser.rs
cp "$g/oracle/adapter/pack.rs" "$g/oracle/adapter/errors.tsv" "$g/oracle/emit.rs" encode.rs lib/parser/
motion=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_motion-*.rlib' | sort | head -1)
rustc --edition 2024 -O -C panic=abort --crate-name capture --crate-type rlib lib/lib.rs --extern "exact_motion=$motion" "${deps[@]}" -o libcapture.rlib
rustc --edition 2024 -O -C panic=abort "$g/oracle/grammar.rs" "${deps[@]}" --extern capture=libcapture.rlib -o grammar
./grammar <"$g/oracle/grammar.txt" >grammar.out
./grammar <"$g/oracle/surface.txt" >surface.out
