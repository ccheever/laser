# Keep the production join intact. The checked decoder lives at the ABI
# boundary and uses the same document reader as the lead's aggregate.
cat joined.lsrk >bridge.lsrk
sed 's/^pub fn /fn /' "$group/../shared/document.lsrk" >>bridge.lsrk
cat "$group/oracle/reader.lsrk" >>bridge.lsrk
"$LASER" build bridge.lsrk --release --lean --target=native64 --emit-abi "$here/bridge" --static-lib "$here/libbridge.a" >bridge.log
python3 "$group/oracle/adapter/controls.py" instrument
rustc --edition 2024 --crate-name inline_ffi --crate-type rlib instrumented.rs -O -L "$here" -l static=bridge -o libinline_ffi.rlib
