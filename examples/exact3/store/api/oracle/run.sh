join_sources() {
    local part
    for part in "$@"; do
        cat "$part"
        if [ "${part##*/}" = types.lsrk ]; then printf '\n'; fi
    done
}
{
    if [ "$id" = sm ]; then join_sources "$X/store/api/store.lsrk"; fi
    join_sources "$dir"/*.lsrk "$dir/oracle/replay.lsrk"
    if [ -f "$dir/oracle/adapter/abi.lsrk" ]; then cat "$dir/oracle/adapter/abi.lsrk"; fi
} > "$id.lsrk"
cat "$id.lsrk" "$dir/oracle/vectors.lsrk" > "${id}_tests.lsrk"
"$LASER" test "${id}_tests.lsrk" --target=native64 --json | tee "$id-tests.json"
if [ "$mode" != k ]; then python3 "$common/mutate.py" "$id" "$dir"; fi
for target in native64 wasm32; do
    "$LASER" verify "$id.lsrk" --lean --target="$target" --json >"$id-$target.json"
    node -e 'const j=require("./"+process.argv[1]); if(!j.ok)process.exit(1); console.log(process.argv[1],j.lean_approved_sites,j.lean_total_sites)' "$id-$target.json"
done
"$LASER" build "$id.lsrk" --target=native64 --release --lean --emit-abi "$id" >"$id-native.log"
wasm=yes
if ! command -v wasm-ld >/dev/null && [ "$(uname)" = Linux ]; then
    wasm=no
    echo "wasm-ld missing, verified wasm32 but cannot link or replay" >&2
else
    "$LASER" build "$id.lsrk" --target=wasm32 --release --lean --wasm-ld-arg -z --wasm-ld-arg stack-size=2097152 -o "$id.wasm"
fi
clang -std=c11 -O3 -ffp-contract=off -c "$id/$id.c" -o "$id.o"
ar rcs "lib$id.a" "$id.o"
if [ "$id" != sfl ]; then source "$common/adapter/backing.sh"; fi
if [ "$mode" = k ]; then exit 0; fi
source "$common/setup.sh"
cat "$dir/oracle/compare.rs" > "$id.rs"
if [ "$id" = sfl ]; then sed '/^#\[test\]/,$d' reference/store/files/tests/interface.rs >> "$id.rs"; fi
sed "s/PREFIX/$id/g" "$common/driver.rs" >> "$id.rs"
compile_oracle() {
    local lib=$CARGO_TARGET_DIR/$1
    shift
    rustc --edition 2021 -O -L "dependency=$lib/deps" \
        --extern exact_store_api="$lib/libexact_store_api.rlib" \
        --extern exact_store_files="$lib/libexact_store_files.rlib" \
        --extern exact_store_memory="$lib/libexact_store_memory.rlib" \
        --extern exact_game_durable="$lib/libexact_game_durable.rlib" "$id.rs" "$@"
}
compile_oracle debug --cfg harvest -C debug-assertions=yes -A dead_code -A unused_imports -o "$id-collect"
"./$id-collect" | tee "$id-count"
python3 "$common/vectors.py" "$id" "$dir" > "$id-vectors.txt"
cmp "$id-vectors.txt" "$dir/oracle/vectors.lsrk"
for config in debug release; do
    flags=(-C debug-assertions=yes)
    if [ "$config" = release ]; then flags=(-C debug-assertions=no); fi
    compile_oracle "$config" "${flags[@]}" -C link-arg="$id.o" -o "$id-$config"
    "./$id-$config" | tee "$id-$config.count"
    cp "$id.out" "$id-$config.out"
    if [ "$wasm" = yes ]; then
        node "$common/wasm.js" "$id" | tee "$id-$config.wasm-count"
    fi
done
