set -eu
source /home/ccheever/k-port/lanes/filesystem/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch" CARGO_PROFILE_TEST_DEBUG=0
cd "$LANE_ROOT/laser/examples/exact3/filesystem"
bash oracle/prepare.sh
cd "$TMPDIR/overlay"
rm -f filesystem/build.rs filesystem/src/{cli,testing,host}.rs
cp "$LANE_ROOT/rust/filesystem/src/"*.rs filesystem/src/
cargo test --offline --locked -p contract --no-fail-fast -- --test-threads=2
