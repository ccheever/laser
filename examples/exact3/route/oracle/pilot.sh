source "$(dirname "$0")/env.sh"
here="$PWD"
tree="${LASER_TREE:-$(git rev-parse --show-toplevel)}"
pin=$(cat "$S/route-pin")
git -C "$tree" rev-parse --verify "$pin^{commit}" > "$S/pilot-pin"
cmp "$S/route-pin" "$S/pilot-pin"
mkdir -p "$S/compiler-$pin"
cd "$S/compiler-$pin"
git -C "$tree" archive "$pin" Cargo.toml Cargo.lock crates | tar -xf -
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
