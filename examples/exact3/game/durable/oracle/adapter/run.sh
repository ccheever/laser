cd "$S"
root="$S/integrate-gdur"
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
clang -std=c11 -O3 -ffp-contract=off -Igdur "$dir/oracle/adapter/table.c" libgdur.a -o gdur-table
./gdur-table > "$dst/refusal.rs"
clang -std=c11 -O3 -Igdur "$dir/oracle/adapter/edge.c" libgdur.a -o gdur-edge
./gdur-edge
echo "gdur inspect terminal u32 cursor passed"
cd "$root/game"
python3 "$dir/oracle/adapter/isolate.py"
source "$common/adapter/trace.sh" "$root/game/durable"
python3 "$common/adapter/audit.py" "$root/game/durable/src/lib.rs"
cargo generate-lockfile --offline
export RUSTFLAGS="-L native=$S"
cargo test --offline --locked -p exact-game-durable -p exact-game-hosted --tests
