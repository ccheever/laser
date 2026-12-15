# Link the scratch crate as its own rlib so no Cargo fingerprint can select
# the capture version when comparing complete Rust and adapter results.
src="$view"
source "$view/../oracle/compile.sh"
python3 "$view/oracle/cases.py"
compile_driver compare
./compare cases.bin inputs.bin > stock.out
rustc --edition 2021 --crate-name adapted --crate-type rlib -C panic=abort work/contract/syntax/src/lib.rs "${deps[@]}" --extern "exact_motion=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_motion-*.rlib' | head -1)" -L "$here" --extern "view_ffi=$here/libview_ffi.rlib" -o libadapted.rlib
rustc --edition 2024 -C panic=abort "$view/oracle/compare.rs" "${deps[@]}" -L "$here" --extern "contract_syntax=$here/libadapted.rlib" -o integrated
./integrated cases.bin inputs.bin > actual.out
cmp stock.out actual.out
wc -l stock.out
