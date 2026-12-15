rustc --edition 2024 --crate-name walk_ffi --crate-type rlib "$here/abi/walk.rs" -O -L "$here" -l static=walk -o "$here/libwalk_ffi.rlib"
driver bench --extern "walk_ffi=$here/libwalk_ffi.rlib" -L "$here"
./bench
