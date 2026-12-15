source /Users/ccheever/k-port/lanes/num/lane-env.sh
set -euo pipefail
d="$LANE_ROOT/scratch"
export TMPDIR="$d"
src="$LANE_ROOT/laser/examples/exact3/num/oracle/adapter"
cd "$LANE_ROOT/rust"
w="$d/integrated"
mkdir -p "$w/num/src" "$w/color"
sed 's/^members=.*/members=["num","color"]/' "$d/stock/Cargo.toml" > "$w/Cargo.toml"
cp color/Cargo.toml "$w/color/"
ln -sfn "$PWD/color/src" "$w/color/src"
cp num/Cargo.toml "$w/num/"
cp "$src/lib.rs" "$w/num/src/"
for test in tests text_tests piece_tests; do
    ln -sfn "$PWD/num/src/$test.rs" "$w/num/src/$test.rs"
done
# Preserve the entire inline test module verbatim. No Rust printer.
cat "$src/js.rs" > "$w/num/src/js.rs"
sed -n '/^#\[cfg(test)\]/,$p' num/src/js.rs >> "$w/num/src/js.rs"
rustc --edition 2021 "$src/names.rs" --extern num_k="$d/libnum_k.rlib" -o "$d/names"
"$d/names" > "$w/num/src/names.rs"
export RUSTFLAGS="-Ldependency=$d --extern num_k=$d/libnum_k.rlib"
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo generate-lockfile --offline --manifest-path "$w/Cargo.toml"
cargo test --offline --locked --manifest-path "$w/Cargo.toml" --release --target-dir "$d/integrated-target" -j 1 -p exact-num -p exact-color -- --test-threads=1
