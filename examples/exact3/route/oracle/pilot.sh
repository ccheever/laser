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
python3 "$here/oracle/link.py" pilot "$here/oracle/pilot.rs" -o "$S/pilot-route"
cd "$S"
./pilot-route > pilot-results.log
tail -1 pilot-results.log
