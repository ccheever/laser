set -eu
export FS_WASM_CLANG="${LASER_WASM_CC:-clang}"
export LASER_WASM_CC="$PWD/oracle/wasm-cc.py"
cat "$TMPDIR/fs.lsrk" > "$TMPDIR/wasmfs.lsrk"
sed 's/^fn fs_replay(/pub fn fs_replay(/' oracle/replay.lsrk >> "$TMPDIR/wasmfs.lsrk"
"$LASER" build "$TMPDIR/wasmfs.lsrk" --release --lean --target=wasm32 -o "$TMPDIR/fs.wasm" --wasm-ld-arg -zstack-size=2097152
node oracle/wasm.mjs
