cd "$S"
root="$S/integrate-gd"
mkdir -p "$root/apple" "$root/android"
cp "$RUST_TREE/package.json" "$root/"
for tree in game gpu apple/world android/shell; do
    mkdir -p "$root/$tree"
    cp -Rp "$RUST_TREE/$tree/." "$root/$tree/"
done
dst="$root/game/durable/src"
# Reuse only declarations, never the Rust implementation.
sed -n '11,30p;57,66p;78,87p;99,110p' "$RUST_TREE/game/durable/src/lib.rs" >"$dst/lib.rs"
cat "$common/adapter/slices.rs" "$S/backing.rs" "$dir/oracle/adapter/lib.rs" >>"$dst/lib.rs"
clang -std=c11 -O3 -ffp-contract=off -Igd "$dir/oracle/adapter/table.c" libgd.a -o gd-table
./gd-table > "$dst/refusal.rs"
cd "$root/game"
python3 "$dir/oracle/adapter/isolate.py"
source "$common/adapter/trace.sh" "$root/game/durable"
cargo generate-lockfile --offline
export RUSTFLAGS="-L native=$S"
cargo test --offline --locked -p exact-game-durable -p exact-game-hosted --tests
