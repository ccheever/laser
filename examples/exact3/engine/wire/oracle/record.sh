set -eu
name=$1
dir="$TMPDIR/$name"
src=$PWD
driver="$EXACT3_DIR/engine/wire/oracle"
mkdir -p "$dir/ref"
cd "$dir/ref"
python3 "$driver/workspace.py" "$name"
cargo metadata --offline --format-version 1 >metadata.json
cat "$src/oracle/vectors.rs" >"bench_$name/src/main.rs"
if [ -f "$src/oracle/harvest.py" ]; then
  python3 "$src/oracle/harvest.py" >>"bench_$name/src/main.rs"
fi
if [ "$name" = op ]; then
  rustc --edition=2021 -O "$driver/debug.rs" -o "$dir/debug"
  "$dir/debug" | sed 's/WIRE_DEBUG/OP_DEBUG/' > "$dir/debug_data.lsrk"
  cmp "$src/debug_data.lsrk" "$dir/debug_data.lsrk"
  export CARGO_PROFILE_RELEASE_PANIC=unwind
fi
cargo build --release --offline --locked -p "bench_$name"
"$CARGO_TARGET_DIR/release/bench_$name" >"$dir/vectors.lsrk"
grep -c 'return false' "$dir/vectors.lsrk"

if [ "$name" = wire ]; then
  cd "$dir"
  rustc --edition=2021 -O "$src/oracle/debug.rs" -o debug
  ./debug >debug_data.lsrk
  cmp "$src/debug_data.lsrk" debug_data.lsrk
  python3 "$src/oracle/tables.py" "$CARGO_TARGET_DIR/release/table_oracle"
fi
