rustc --edition 2024 --crate-name members --crate-type rlib abi/joined.rs -O \
    -L "$here" -l static=members -o "$here/libmembers.rlib"
if [[ ${1:-} == bench ]]; then
    compile_driver bench -C lto=thin --extern "members=$here/libmembers.rlib" -L "$here"
    ./bench
    exit 0
fi
