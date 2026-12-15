set -eu
bash oracle/prepare.sh refresh
export VECTOR_FILE="$TMPDIR/answers.jsonl"
src="$TMPDIR/overlay/filesystem/src"
rm -f "$TMPDIR/overlay/filesystem/build.rs" "$src/host.rs"
mkdir -p "$TMPDIR/overlay/filesystem/tests"
cp oracle/probes.rs "$TMPDIR/overlay/filesystem/tests/probes.rs"
export API_RECORD="$TMPDIR/stock-api.json"
rm -f "$API_RECORD"
cp "$RUST_TREE/filesystem/src/"*.rs "$src/"
cp oracle/harvest.rs "$src/tests.rs"
: > "$VECTOR_FILE"
cd "$TMPDIR/overlay"
cargo test --offline --locked --release -p exact-filesystem -- --test-threads=1
