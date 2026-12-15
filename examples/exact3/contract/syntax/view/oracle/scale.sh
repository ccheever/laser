rustc --edition 2024 -O -C panic=abort "$view/oracle/scale.rs" "${deps[@]}" -L "$here" --extern "$stock" --extern "adapted=$here/libadapted.rlib" -o scale
./scale | tee scale.log
