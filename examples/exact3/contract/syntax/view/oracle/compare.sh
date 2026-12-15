# The release driver only links stock. Make separate rlibs for the adapter
# and for observations. Neither may stand in for the release result.
src="$view"
source "$view/../oracle/compile.sh"
python3 "$view/oracle/cases.py"
compile_driver compare
./compare cases.bin > expected.out
./compare inputs.bin > stock.out
motion=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_motion-*.rlib' -print -quit)
source "$view/oracle/observe.sh"
rustc --edition 2021 --crate-name adapted --crate-type rlib -C panic=abort work/contract/syntax/src/lib.rs "${deps[@]}" --extern "exact_motion=$motion" -L "$here" --extern "view_ffi=$here/libview_ffi.rlib" -o libadapted.rlib
rustc --edition 2024 -C panic=abort "$view/oracle/compare.rs" "${deps[@]}" -L "$here" --extern "contract_syntax=$here/libadapted.rlib" -o integrated
: > calls.bin
CS_VIEW_TRACE=1 ./integrated cases.bin > traced.out 2> offsets.txt
cmp expected.out traced.out
./integrated inputs.bin > actual.out
cmp stock.out actual.out
wc -l expected.out stock.out
python3 "$view/oracle/trace.py"
python3 "$view/oracle/edges.py" | tee edges.log
