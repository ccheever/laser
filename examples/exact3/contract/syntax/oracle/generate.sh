rustc --edition 2024 -O -C panic=abort "$src/oracle/generated.rs" "${deps[@]}" -L "$here" \
    --extern syntax_ffi=libskip.rlib --extern original=liboriginal.rlib --extern installed=libinstalled.rlib -o generated
./generated 1000000 0 |tee generated.log
python3 -B "$src/oracle/skipped.py" |tee skipped.log
