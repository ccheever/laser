source "$LANE_ROOT/lane-env.sh"
source oracle/env.sh
here="$PWD"
cd "$LANE_ROOT/laser"
# Refuse to mix a changed interpreter or lowering with the pinned CLI.
git diff --exit-code "$(cat "$S/route-pin")" -- crates/laser-{ir,pilot,syntax,verify} > "$S/pilot.diff"
export CARGO_TARGET_DIR="$S/pilot-lib"
cargo build --locked --offline --release -p laser-pilot -p laser-verify
d="$CARGO_TARGET_DIR/release/deps"
libs=()
for dep in pilot ir syntax verify; do
    matching=("$d"/liblaser_"$dep"-*.rlib)
    test "${#matching[@]}" -eq 1
    libs+=(--extern "laser_$dep=${matching[0]}")
done
rustc --edition=2024 -O -C lto=thin -L dependency="$d" "${libs[@]}" "$here/oracle/pilot.rs" -o "$S/pilot-route"
cd "$S"
./pilot-route > pilot-results.log
tail -1 pilot-results.log
