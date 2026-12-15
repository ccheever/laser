set -eu
source "$LANE_ROOT/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch" CARGO_HOME="$LANE_ROOT/scratch/cargo-home"
name=$1
dir="$TMPDIR/$name"
src=$PWD
driver="$LANE_ROOT/laser/examples/exact3/engine/wire/oracle"
mkdir -p "$dir/ref"
cd "$dir/ref"
python3 "$driver/workspace.py" "$name"
cargo metadata --offline --format-version 1 >metadata.json
cat "$src/oracle/vectors.rs" >"bench_$name/src/main.rs"
if [ -f "$src/oracle/harvest.py" ]; then
  python3 "$src/oracle/harvest.py" >>"bench_$name/src/main.rs"
fi
cargo build --release --offline --locked -p "bench_$name"
"$CARGO_TARGET_DIR/release/bench_$name" >"$dir/vectors.lsrk"
grep -c 'return false' "$dir/vectors.lsrk"
