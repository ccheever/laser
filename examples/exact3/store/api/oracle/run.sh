# Source from Bash after setup.sh with one of gd, sa, sf or sm.
set -eu
cd "$S"
id=$1
common=$X/store/api/oracle
case $id in
 gd) dir=$X/game/durable ;;
 sa) dir=$X/store/api ;;
 sf) dir=$X/store/files ;;
 sm) dir=$X/store/memory ;;
esac
{
    if [ "$id" = sm ]; then cat "$X"/store/api/{bytes,api,batch,utf8}.lsrk; fi
    cat "$dir"/*.lsrk "$dir/oracle/replay.lsrk"
} > "$id.lsrk"
"$LASER" test "$id.lsrk" --target=native64 --json
for target in native64 wasm32; do
    "$LASER" verify "$id.lsrk" --lean --target="$target" --json >"$id-$target.json"
    node -e 'const j=require("./"+process.argv[1]); if(!j.ok)process.exit(1); console.log(process.argv[1],j.lean_approved_sites,j.lean_total_sites)' "$id-$target.json"
done
"$LASER" build "$id.lsrk" --target=native64 --release --lean --emit-abi "$id" >"$id-native.log"
"$LASER" build "$id.lsrk" --target=wasm32 --release --lean --wasm-ld-arg -z --wasm-ld-arg stack-size=2097152 -o "$id.wasm"
clang -std=c11 -O3 -ffp-contract=off -c "$id/$id.c" -o "$id.o"
cat "$dir/oracle/compare.rs" > "$id.rs"
if [ "$id" = sf ]; then sed "/^#\\[test\\]/,\$d" reference/store/files/tests/interface.rs >> "$id.rs"; fi
sed "s/PREFIX/$id/g" "$common/driver.rs" >> "$id.rs"
for config in debug release; do
    lib=$CARGO_TARGET_DIR/$config
    flags=(-C debug-assertions=yes)
    if [ "$config" = release ]; then flags=(-C debug-assertions=no); fi
    rustc --edition 2021 -O "${flags[@]}" -C link-arg="$id.o" -L "dependency=$lib/deps" \
        --extern exact_store_api="$lib/libexact_store_api.rlib" \
        --extern exact_store_files="$lib/libexact_store_files.rlib" \
        --extern exact_store_memory="$lib/libexact_store_memory.rlib" \
        --extern exact_game_durable="$lib/libexact_game_durable.rlib" "$id.rs" -o "$id-$config"
    "./$id-$config"
    node "$common/wasm.js" "$id"
done
