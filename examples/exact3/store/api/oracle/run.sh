export LC_ALL=C  # Stable glob order in the joined K on both hosts.
join_sources() {
    local part
    for part in "$@"; do
        cat "$part"
        if [ "${part##*/}" = types.lsrk ]; then printf '\n'; fi
    done
}
{
    if [ "$id" = sapi ]; then join_sources "$dir/shared/refusal.lsrk"; fi
    if [ "$id" = sm ]; then join_sources "$X/store/api/store.lsrk"; fi
    if [ "$id" = gdur ]; then join_sources "$dir/shared/session.lsrk"; fi
    if [ "$id" = sfl ]; then join_sources "$dir/shared/io.lsrk"; fi
    join_sources "$dir"/*.lsrk "$dir/oracle/replay.lsrk"
    if [ -f "$dir/oracle/adapter/abi.lsrk" ]; then cat "$dir/oracle/adapter/abi.lsrk"; fi
} > "$id.lsrk"
cat "$id.lsrk" "$dir/oracle/vectors.lsrk" > "${id}_tests.lsrk"
if [ "$id" = sapi ]; then sed '/^from "/d' "$dir/shared/refusal_tests.lsrk" >> "${id}_tests.lsrk"; fi
if [ "$id" = sfl ]; then sed '/^from "/d' "$dir/shared/io_tests.lsrk" >> "${id}_tests.lsrk"; fi
timed 180 "$LASER" test "${id}_tests.lsrk" --target=native64 --json | tee "$id-tests.json"
python3 "$common/test_report.py" "$id-tests.json" "${id}_tests.lsrk"
if [ "$mode" != k ]; then timed 900 python3 "$common/mutate.py" "$id" "$dir"; fi
for target in native64 wasm32; do
    timed 180 "$LASER" verify "$id.lsrk" --lean --target="$target" --json >"$id-$target.json"
    timed 120 node -e 'const j=require("./"+process.argv[1]); if(!j.ok)process.exit(1); console.log(process.argv[1],j.lean_approved_sites,j.lean_total_sites)' "$id-$target.json"
done
timed 180 "$LASER" build "$id.lsrk" --target=native64 --release --lean --emit-abi "$id" >"$id-native.log"
wasm=yes
if ! command -v wasm-ld >/dev/null && [ "$(uname)" = Linux ]; then
    wasm=no
    echo "wasm-ld missing, verified wasm32 but cannot link or replay" >&2
else
    # test_sapi_large_copy alone holds two 1 MiB arrays, plus frame overhead.
    stack=2097152
    if [ "$id" = sapi ]; then stack=4194304; fi
    timed 180 "$LASER" build "$id.lsrk" --target=wasm32 --release --lean --wasm-ld-arg -z --wasm-ld-arg stack-size="$stack" -o "$id.wasm"
fi
timed 120 clang -std=c11 -O3 -ffp-contract=off -c "$id/$id.c" -o "$id.o"
timed 60 ar rcs "lib$id.a" "$id.o"
if [ "$id" != sfl ]; then stage "$common/adapter/backing.sh"; fi
if [ "$id" = sapi ]; then timed 180 python3 "$dir/oracle/refusal.py" "$wasm"; fi
if [ "$id" = sfl ]; then timed 180 python3 "$dir/oracle/shared.py" "$wasm"; fi
if [ "$mode" = k ]; then exit 0; fi
stage "$common/setup.sh"
cat "$dir/oracle/compare.rs" > "$id.rs"
if [ "$id" = sapi ]; then sed '/^from "/d' "$dir/shared/refusal_tests.lsrk" >> "${id}_tests.lsrk"; fi
if [ "$id" = sfl ]; then sed '/^#\[test\]/,$d' reference/store/files/tests/interface.rs >> "$id.rs"; fi
sed "s/PREFIX/$id/g" "$common/driver.rs" >> "$id.rs"
compile_oracle() {
    local arg
    local -a libs=()
    while IFS= read -r arg; do libs+=("$arg"); done < "$1-args"
    shift
    timed 120 rustc --edition 2021 -O "${libs[@]}" "$id.rs" "$@"
}
compile_oracle debug --cfg harvest -C debug-assertions=yes -A dead_code -A unused_imports -o "$id-collect"
timed 120 "./$id-collect" | tee "$id-count"
timed 120 python3 "$common/vectors.py" "$id" "$dir" > "$id-vectors.txt"
cmp "$id-vectors.txt" "$dir/oracle/vectors.lsrk"
for config in debug release; do
    flags=(-C debug-assertions=yes)
    if [ "$config" = release ]; then flags=(-C debug-assertions=no); fi
    compile_oracle "$config" "${flags[@]}" -C link-arg="$id.o" -o "$id-$config"
    timed 120 "./$id-$config" | tee "$id-$config.count"
    cp "$id.out" "$id-$config.out"
    if [ "$wasm" = yes ]; then
        timed 120 node "$common/wasm.js" "$id" | tee "$id-$config.wasm-count"
    fi
done
