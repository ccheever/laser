n=${#deps[@]}
paths=("${deps[@]:0:n-4}" --extern "${deps[n-1]}")
link=(-L "$PWD" --extern "migration_ffi=$PWD/libmigration_ffi.rlib")
rustc --edition 2021 -C panic=abort -O --crate-name adapted --crate-type rlib work/contract/syntax/src/lib.rs "${paths[@]}" "${link[@]}" -o libadapted.rlib
cp "$dir/oracle/compare.rs" .
rustc --edition 2021 -C panic=abort -O compare.rs "${deps[@]}" "${link[@]}" --extern adapted=libadapted.rlib -o compare
./compare verify | tee compared
