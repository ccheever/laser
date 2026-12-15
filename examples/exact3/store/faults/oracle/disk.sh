source "$LANE_ROOT/lane-env.sh"
set -eu
export DISK_VECTORS="$S/disk.bin"
: > "$DISK_VECTORS"
mkdir -p "$W/faults/tests/record"
cp oracle/disk.rs "$W/faults/tests/record/mod.rs"
sed 's/use exact_store_faults::{Files, UNIT};/mod record; use record::Files; use exact_store_faults::UNIT;/;s/\&exact_store_faults::Crash/\&record::Crash/g' "$LANE_ROOT/rust/store/faults/tests/disk.rs" >"$W/faults/tests/recorded.rs"
cargo test --manifest-path "$W/Cargo.toml" --offline --locked -p exact-store-faults --test recorded -- --test-threads=1
