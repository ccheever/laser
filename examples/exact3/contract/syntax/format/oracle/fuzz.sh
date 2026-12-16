cp "$group/oracle/fuzz.rs" fuzz.rs
rustc --edition=2024 -O -Cpanic=abort fuzz.rs @stock.args --extern "format_ffi=$TMPDIR/libformat_ffi.rlib" -L "$TMPDIR" -o fuzz
./fuzz | tee fuzz.log
