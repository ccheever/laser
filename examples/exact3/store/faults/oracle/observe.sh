set -euo pipefail
here=$PWD
export W="$S/faults-observe"
export CARGO_TARGET_DIR="$S/observed-target"
export OBSERVED="$S/observed.bin"
: >"$OBSERVED"
mkdir -p "$W"
cp -R "$RUST_TREE"/store/{files,faults} "$W/"
cp "$S/faults-oracle/Cargo.toml" "$W"
cd "$W"
cat "$here/oracle/observe.rs" >>faults/src/explorer.rs
echo "pub use explorer::{record_prefixes,record_result};" >>faults/src/lib.rs
sed 's/{explore, replay, /{/' faults/tests/explorer.rs >faults/tests/observed.rs
cat "$here/oracle/visits.rs" >>faults/tests/observed.rs
cargo generate-lockfile --offline
cargo test --offline --locked --release -p exact-store-faults --test observed -- --test-threads=1
cp "$OBSERVED" "$S/observed-active.bin"
cargo test --offline --locked --release -p exact-store-faults --test observed -- --ignored --test-threads=1
