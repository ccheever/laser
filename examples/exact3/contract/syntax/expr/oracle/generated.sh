python3 -B "$g/oracle/trial.py"
python3 -B "$g/oracle/debug.py" trial
rustc --edition 2024 -O -C panic=abort --crate-name trial --crate-type rlib trial/lib.rs --extern "exact_motion=$motion" "${deps[@]}" -L "$here" --extern syntax_ffi=libsyntax_ffi.rlib -o libtrial.rlib
rustc --edition 2024 -O -C panic=abort "$g/oracle/generated.rs" "${deps[@]}" -L "$here" --extern syntax_ffi=libsyntax_ffi.rlib --extern capture=libcapture.rlib --extern trial=libtrial.rlib -o generated
rustc --edition 2024 -O -C panic=abort "$g/oracle/audit.rs" "${deps[@]}" -L "$here" --extern syntax_ffi=libsyntax_ffi.rlib --extern capture=libcapture.rlib --extern trial=libtrial.rlib -o audit
./audit | tee audit.log
./generated 1000000 0 >even.log &
even=$!
./generated 1000000 1 >odd.log &
odd=$!
failed=0
wait "$even" || failed=1
wait "$odd" || failed=1
cat even.log odd.log | tee generated.log
if [[ $failed != 0 ]]; then exit 1; fi
