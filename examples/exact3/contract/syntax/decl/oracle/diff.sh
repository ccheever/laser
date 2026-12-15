python3 "$group/oracle/inputs.py"
export CS_DECL_TRACE="$here/trace.bin"
: >"$CS_DECL_TRACE"
python3 "$group/oracle/adapter/install.py"
rustc --edition 2024 -C panic=abort --crate-name adapted --crate-type rlib work/contract/syntax/src/lib.rs --extern "exact_motion=$motion" "${deps[@]}" --extern syntax_ffi=libsyntax_ffi.rlib -L "$here" -o libadapted.rlib
rustc --edition 2024 -C panic=abort "$group/oracle/differential.rs" "${deps[@]}" --extern "contract_syntax=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" -o original
rustc --edition 2024 -C panic=abort "$group/oracle/differential.rs" "${deps[@]}" --extern contract_syntax=libadapted.rlib -L "$here" -o adapted
./original <inputs.bin >expected
./adapted <inputs.bin >actual
unset CS_DECL_TRACE
python3 "$group/oracle/pack.py"
