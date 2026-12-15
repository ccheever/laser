set -eu
cd "$RUST_TREE/game"
cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/libs"
mapfile -t libs < <(python3 -c 'import json,sys,os
for d in sorted({os.path.dirname(f) for j in map(json.loads,sys.stdin) for f in j.get("filenames",[])}):
    print("-Ldependency="+d)' < "$TMPDIR/libs")
for name in guards traces; do
    rustc --edition 2021 "$Q/oracle/$name.rs" "${libs[@]}" \
        --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" -o "$TMPDIR/$name"
    "$TMPDIR/$name" >"$TMPDIR/$name.txt"
    cmp "$TMPDIR/$name.txt" "$Q/oracle/$name.txt"
done
