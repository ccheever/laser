rustc --edition 2024 -O -C panic=abort "$dir/oracle/generate.rs" "${deps[@]}" "${link[@]}" --extern "adapted=$here/libadapted.rlib" -o generate
./generate 1000000 | tee generate.log
