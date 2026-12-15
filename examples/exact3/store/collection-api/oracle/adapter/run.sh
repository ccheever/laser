source "$LANE_ROOT/lane-env.sh"
set -eu
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch"
python3 oracle/adapter/build.py
cd "$S/integrated"
export CARGO_TARGET_DIR="$S/adapter-target"
cargo metadata --offline --format-version 1 > "$S/adapter-metadata.json"
cargo test --release --offline --locked --no-fail-fast -p exact-collection-api -p exact-collection > "$S/adapter.log" 2>&1
grep 'test result' "$S/adapter.log"
