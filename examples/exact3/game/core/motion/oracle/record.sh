cd "${RUST_TREE:?}/game"
rust_libs() {
    cargo build --offline --locked "$@" -p exact-game-core --message-format=json > "$TMPDIR/cargo.jsonl"
    core_lib=$(python3 -c 'import json,sys; p,=[p for a in map(json.loads,sys.stdin) for p in a.get("filenames",[]) if p.endswith("/libexact_game_core.rlib")]; print(p)' < "$TMPDIR/cargo.jsonl")
    libs=()
    while IFS= read -r lib; do libs+=("$lib"); done < <(python3 -c 'import json,sys,os; print(*sorted({"-Ldependency="+os.path.dirname(p) for a in map(json.loads,sys.stdin) for p in a.get("filenames",[])}),sep="\n")' < "$TMPDIR/cargo.jsonl")
}
rust_libs
python3 "$here/oracle/fixtures.py"
mkdir "$TMPDIR/hits-stock"
record() {
    cp "$here/oracle/$1.rs" "$TMPDIR"
    CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -Awarnings --extern exact_game_core="$core_lib" \
        "${libs[@]}" "$TMPDIR/$1.rs" -o "$TMPDIR/$1"
    (cd "$TMPDIR" && MOTION_HITS="$TMPDIR/hits-stock" "./$1")
}
record record
record refusals
if [[ ${1:-} == bench ]]; then
    rust_libs --release
    MOTION_ABI="$TMPDIR/abi/motion.rs" rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
        --extern exact_game_core="$core_lib" "${libs[@]}" \
        -Lnative="$TMPDIR" -lstatic=motion "$here/oracle/bench.rs" -o "$TMPDIR/bench"
    cd "$TMPDIR"
    exec python3 "$here/oracle/bench.py"
fi
record bells
record phase
MOTION_ABI="$TMPDIR/abi/motion.rs" rustc --edition 2021 -O -C overflow-checks=yes \
    --extern exact_game_core="$core_lib" "${libs[@]}" -Lnative="$TMPDIR" -lstatic=motion \
    "$here/oracle/differential.rs" -o "$TMPDIR/differential"
"$TMPDIR/differential" | tee "$TMPDIR/generated.log"
cd "$TMPDIR"
