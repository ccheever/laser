python3 "$dir/oracle/skip.py" prepare
mkdir -p bypass-lib
rustc --edition 2021 --crate-type rlib --crate-name migration_ffi bypass.rs -L "$PWD" -l static=migration -o bypass-lib/libmigration_ffi.rlib
shadow=(-L "$PWD/bypass-lib" --extern "migration_ffi=$PWD/bypass-lib/libmigration_ffi.rlib")
rustc --edition 2021 -C panic=abort --crate-name adapted --crate-type rlib work/contract/syntax/src/lib.rs "${paths[@]}" "${shadow[@]}" -o bypass-lib/libadapted.rlib
rustc --edition 2021 -C panic=abort compare.rs "${deps[@]}" "${shadow[@]}" --extern adapted=bypass-lib/libadapted.rlib -o bypass
python3 "$dir/oracle/skip.py" test
