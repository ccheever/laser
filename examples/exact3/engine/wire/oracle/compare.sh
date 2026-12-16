set -eu
name=$1
src=$PWD
if [ "$name" = wire ]; then bash "$src/oracle/generated.sh"; fi
export K_ABI="$TMPDIR/$name"
cd "$K_ABI"
clang -ffp-contract=off -std=c11 -O3 -c "$name.c" -o "$name.o"
cd "$K_ABI/ref"
cp "$src/oracle/main.rs" "bench_$name/src/main.rs"
cargo rustc --release --offline --locked -p "bench_$name" --bin "bench_$name" -- -C link-arg="$K_ABI/$name.o"
cd "$K_ABI"
"$CARGO_TARGET_DIR/release/bench_$name"
