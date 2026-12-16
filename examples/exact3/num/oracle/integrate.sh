set -euo pipefail
src="$NUM_DIR/oracle/adapter"
cd "$RUST_TREE"
w="$d/integrated"
mkdir -p "$w/num/src" "$w/color"
cp "$d/stock/Cargo.toml" "$w/"
mkdir -p "$w/color/tests"
cp "$NUM_DIR/oracle/color_edges.rs" "$w/color/tests/"
cp color/Cargo.toml "$w/color/"
ln -sfn "$PWD/color/src" "$w/color/src"
mkdir -p "$w/num/tests"
cp "$NUM_DIR/oracle/custom.rs" "$NUM_DIR/oracle/debug_flags.rs" "$NUM_DIR/oracle/limits.rs" "$w/num/tests/"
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
export CARGO_ENCODED_RUSTFLAGS="-Ldependency=$d"$'\x1f'"--extern"$'\x1f'"num_k=$d/libnum_k.rlib"
export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
cargo generate-lockfile --offline --manifest-path "$w/Cargo.toml"
cargo test --offline --locked --manifest-path "$w/Cargo.toml" --release --target-dir "$d/integrated-target" -j 1 -p exact-num -p exact-color -- --test-threads=1
