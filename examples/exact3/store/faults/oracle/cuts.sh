set -eu
export CUTS="$S/cuts.bin"
: >"$CUTS"
mkdir -p "$W/faults/tests/cuts"
cp oracle/cuts.rs "$W/faults/tests/cuts/mod.rs"
sed 's/use exact_store_faults::{NativeCut, NativeOp};/mod cuts; use cuts::NativeCut; use exact_store_faults::NativeOp;/' "$RUST_TREE/store/faults/tests/native.rs" >"$W/faults/tests/cases.rs"
cargo test --offline --locked --manifest-path "$W/Cargo.toml" -p exact-store-faults --test cases -- --test-threads=1
