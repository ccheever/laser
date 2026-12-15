source "$LANE_ROOT/lane-env.sh"
set -eu
bash oracle/build.sh >"$S/bench-faults-build.log"
rustc --edition 2021 -O -C panic=abort -L dependency="$CARGO_TARGET_DIR/release/deps" --extern exact_store_faults="$CARGO_TARGET_DIR/release/libexact_store_faults.rlib" -L "$S" -lstatic=faults oracle/bench.rs -o "$S/fbench"
"$S/fbench"
