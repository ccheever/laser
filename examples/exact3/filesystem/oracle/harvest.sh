set -eu
source /home/ccheever/k-port/lanes/filesystem/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch" VECTOR_FILE="$LANE_ROOT/scratch/answers.jsonl"
cd "$LANE_ROOT/laser/examples/exact3/filesystem"
bash oracle/prepare.sh
src="$TMPDIR/overlay/filesystem/src"
rm -f "$TMPDIR/overlay/filesystem/build.rs" "$src/host.rs"
mkdir -p "$TMPDIR/overlay/filesystem/tests"
cp oracle/probes.rs "$TMPDIR/overlay/filesystem/tests/probes.rs"
export API_RECORD="$TMPDIR/stock-api.json"
cp "$LANE_ROOT/rust/filesystem/src/"*.rs "$src/"
cp oracle/harvest.rs "$src/tests.rs"
: > "$VECTOR_FILE"
cd "$TMPDIR/overlay"
cargo test --offline --locked --release -p exact-filesystem -- --test-threads=1
