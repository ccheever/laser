rustc --edition 2024 --crate-name walk_ffi --crate-type rlib "$here/abi/walk.rs" -O -L "$here" -l static=walk -o "$here/libwalk_ffi.rlib"
# Reuse the exact allocation and projection path of the Rust bridge.
export WALK_COLLECT="$here/collect.rs"
{
  echo "impl<'a> Doc<'a> {"
  sed -n '/^    fn collect(/,/^    }$/p' "$group/oracle/adapter/walk.rs"
  echo "}"
} > "$WALK_COLLECT"
driver bench --extern "walk_ffi=$here/libwalk_ffi.rlib" -L "$here"
./bench
driver bench --cfg walk_memory --extern "walk_ffi=$here/libwalk_ffi.rlib" -L "$here"
./bench
