source "$LANE_ROOT/lane-env.sh"
set -eu
here="$PWD"
source oracle/workspace.sh reader-bench
cargo build --offline --locked --release -p exact-store-reader
cd "$here"
bash oracle/build.sh >"$S/bench-reader-build.log"
rustc --edition 2021 -O -C panic=abort -L dependency="$CARGO_TARGET_DIR/release/deps" --extern exact_store_reader="$CARGO_TARGET_DIR/release/libexact_store_reader.rlib" -L "$S" -lstatic=rd oracle/bench.rs -o "$S/rbench"
"$S/rbench"
