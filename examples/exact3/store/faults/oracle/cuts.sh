source "$LANE_ROOT/lane-env.sh"
set -eu
export CUTS="$S/cuts.bin"
: >"$CUTS"
cp oracle/cuts.rs "$S/cuts.rs"
sed 's/use exact_store_faults::{NativeCut, NativeOp};/mod cuts; use cuts::NativeCut; use exact_store_faults::NativeOp;/' "$LANE_ROOT/rust/store/faults/tests/native.rs" >"$S/cases.rs"
rustc -O --edition 2021 --test -L dependency="$CARGO_TARGET_DIR/debug/deps" --extern exact_store_faults="$(find "$CARGO_TARGET_DIR/debug/deps" -name 'libexact_store_faults-*.rlib' -print -quit)" "$S/cases.rs" -o "$S/cases"
"$S/cases" --test-threads=1
