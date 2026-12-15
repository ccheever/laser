# The API and input batch are identical. Time calls through the public
# Memory type, including marshaling, allocation, and release of results.
cd "$S"
flags=(--edition 2021 -O -C overflow-checks=yes -C codegen-units=1 -L "native=$S")
rustc "${flags[@]}" --crate-type rlib --crate-name exact_store_api \
    reference/store/api/src/lib.rs -o libscale_api.rlib
flags+=(--extern "exact_store_api=$S/libscale_api.rlib")
rustc "${flags[@]}" --crate-type rlib --crate-name exact_store_memory \
    reference/store/memory/src/lib.rs -o libstock.rlib
rustc "${flags[@]}" --crate-type rlib --crate-name exact_store_memory \
    integrate-sm/store/memory/src/lib.rs -o libintegrated.rlib
rustc "${flags[@]}" --extern "exact_store_memory=$S/libintegrated.rlib" "$dir/oracle/scale.rs" -o scale-k
rustc "${flags[@]}" --extern "exact_store_memory=$S/libstock.rlib" "$dir/oracle/scale.rs" -o scale-rust
./scale-k >/dev/null
./scale-rust >/dev/null
echo '4096 rows x 512 value bytes. Microseconds per commit, 256 gets, forward scan, reverse scan'
for arm in rust k k rust rust k; do
    printf '%s ' "$arm"
    "./scale-$arm"
done
