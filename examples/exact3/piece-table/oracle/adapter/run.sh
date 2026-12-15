source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
source oracle/env.sh
export PORT_DIR="$PWD" BINDINGS="$s/abi/port.rs" CARGO_NET_OFFLINE=true RUST_TEST_THREADS=1
ref="$LANE_ROOT/rust"
dir=$(mktemp -d "$s/loop.XXXXXX")
cp -cR "$ref/." "$dir"
if [ "${1:-}" != stock ]; then
    cp oracle/adapter/lib.rs "$dir/piece-table/src/lib.rs"
    sed -n '/^#\[cfg(test)\]/,$p' "$ref/piece-table/src/source.rs" >> "$dir/piece-table/src/lib.rs"
fi
cd "$dir"
git init -q
git add -f .
printf '[workspace]\nresolver="2"\nmembers=["piece-table","loop"]\n' > Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p' "$ref/Cargo.toml" >> Cargo.toml
export RUSTFLAGS="-L native=$s -l static=port"
cargo metadata --offline --format-version 1 > "$s/loop-meta.json"
cargo test --offline --locked --no-fail-fast -p exact-piece-table -p exact-loop
