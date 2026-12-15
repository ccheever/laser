source "$(dirname "$0")/env.sh"
mkdir -p "$S/ref"
cp -R "$R" "$LANE_ROOT/rust/explore" "$S/ref/"
cp oracle/model.lock "$S/ref/model/Cargo.lock"
cd "$S/ref/model"
cargo test --release --offline --locked -- --nocapture > "$S/tests.log"
cargo build --release --offline --locked
tail -9 "$S/tests.log"
