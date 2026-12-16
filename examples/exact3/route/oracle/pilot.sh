source "$(dirname "$0")/env.sh"
here="$PWD"
tree="${LASER_TREE:-$(git rev-parse --show-toplevel)}"
pin=$(cat "$S/route-pin")
git -C "$tree" rev-parse --verify "$pin^{commit}" > "$S/pilot-pin"
cmp "$S/route-pin" "$S/pilot-pin"
mkdir -p "$S/compiler-$pin"
cd "$S/compiler-$pin"
git -C "$tree" archive "$pin" Cargo.toml Cargo.lock crates std | tar -xf -
export CARGO_TARGET_DIR="$S/pilot-lib"
cargo build --locked --offline --release -p laser-pilot -p laser-verify -p laser-ir -p laser-syntax
d="$CARGO_TARGET_DIR/release"
libs=()
for dep in pilot ir syntax verify; do
    libs+=(--extern "laser_$dep=$d/liblaser_$dep.rlib")
done
while read -r dir; do libs+=("-Ldependency=$dir"); done < <(find "$d" -type d \( -name out -o -name deps \))
rustc --edition=2024 -O -C lto=thin -L dependency="$d" "${libs[@]}" "$here/oracle/pilot.rs" -o "$S/pilot-route"
cd "$S"
./pilot-route > pilot-results.log
tail -1 pilot-results.log
