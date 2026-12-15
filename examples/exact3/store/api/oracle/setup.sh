# Source after lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch"
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
export MACOSX_DEPLOYMENT_TARGET=26.0
export X="$LANE_ROOT/laser/examples/exact3" S="$TMPDIR/check-$id"
mkdir -p "$S"
cd "$S"
mkdir -p reference/store reference/game
for crate in store/api store/files store/memory game/durable; do
    mkdir -p "reference/$crate"
    cp -Rp "$LANE_ROOT/rust/$crate/." "reference/$crate/"
done
cd reference
cat >Cargo.toml <<'TOML'
[workspace]
members = ["store/api","store/files","store/memory","game/durable"]
resolver = "2"
[workspace.package]
edition = "2021"
version = "0.1.0"
license = "MIT"
[profile.release]
codegen-units = 1
overflow-checks = true
TOML
cargo generate-lockfile --offline
cargo test --workspace --offline --locked
cargo build --workspace --offline --locked
cargo build --workspace --release --offline --locked
cd "$S"
