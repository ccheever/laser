set -eu
source "$LANE_ROOT/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch"
export CARGO_HOME="$TMPDIR/cargo-home"
mkdir -p "$TMPDIR/ref"
cd "$TMPDIR/ref"
python3 "$LANE_ROOT/laser/examples/exact3/engine/wire/oracle/prepare.py"
cargo metadata --offline --format-version 1 > "$TMPDIR/metadata.json"
cargo test --release --offline --locked --no-fail-fast -p exact-engine-wire -p exact-stdlib -p exact-style-api -p exact-op
