python3 "$src/oracle/routes.py" bind
rustc --edition 2024 --crate-name members --crate-type rlib abi/observed.rs -O \
    -L "$here" -l static=members -o "$here/libmembers.rlib"
if [[ ${1:-} == bench ]]; then
    python3 "$src/oracle/driver.py" release bench bench --extern "members=$here/libmembers.rlib" -L "$here"
    ./bench
    exit 0
fi
