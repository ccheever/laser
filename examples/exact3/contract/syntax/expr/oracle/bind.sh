rustc --edition 2024 -O --crate-name syntax_ffi --crate-type rlib abi/joined.rs -L "$here" -l static=joined -o libsyntax_ffi.rlib
if [[ ${1:-} == bench ]]; then
    rustc --edition 2024 -C panic=abort -O "$g/oracle/bench.rs" "${deps[@]}" -L "$here" --extern capture=libcapture.rlib --extern syntax_ffi=libsyntax_ffi.rlib -o bench
    ./bench
    exit 0
fi
