cd "${RUST_TREE:?}/game"
rust_libs() {
    cargo build --offline --locked "$@" -p exact-game-core --message-format=json > "$TMPDIR/cargo.jsonl"
    libs=()
    while IFS= read -r lib; do libs+=("$lib"); done < <(python3 -c 'import json,sys,os; print(*sorted({"-Ldependency="+os.path.dirname(p) for a in map(json.loads,sys.stdin) for p in a.get("filenames",[])}),sep="\n")' < "$TMPDIR/cargo.jsonl")
}
rust_libs
python3 "$here/oracle/fixtures.py"
record() {
    cp "$here/oracle/$1.rs" "$TMPDIR"
    CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -Awarnings --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
        "${libs[@]}" "$TMPDIR/$1.rs" -o "$TMPDIR/$1"
    (cd "$TMPDIR" && "./$1")
}
record record
record refusals
if [[ ${1:-} == bench ]]; then
    rust_libs --release
    MOTION_ABI="$TMPDIR/abi/motion.rs" rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" "${libs[@]}" \
        -Lnative="$TMPDIR" -lstatic=motion "$here/oracle/bench.rs" -o "$TMPDIR/bench"
    cd "$TMPDIR"
    exec python3 "$here/oracle/bench.py"
fi
record bells
record phase
cd "$TMPDIR"
