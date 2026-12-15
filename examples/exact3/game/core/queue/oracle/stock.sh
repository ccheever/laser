set -euo pipefail
cd "$RUST_TREE/game"
cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/libs"
libs=()
    while IFS= read -r lib; do libs+=("$lib"); done < <(python3 -c 'import json,sys,os
for d in sorted({os.path.dirname(f) for j in map(json.loads,sys.stdin) for f in j.get("filenames",[])}):
    print("-Ldependency="+d)' < "$TMPDIR/libs")
for name in guards traces; do
    rustc --edition 2021 "$Q/oracle/$name.rs" "${libs[@]}" \
        --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" -o "$TMPDIR/$name"
    "$TMPDIR/$name" >"$TMPDIR/$name.txt"
    cmp "$TMPDIR/$name.txt" "$Q/oracle/$name.txt"
done
export QUEUE_CURRENT="$RUST_TREE/game/core/tests/input_current.rs" QUEUE_NORMALIZED="$TMPDIR/normalized.txt"
rustc --edition 2021 --test "$Q/oracle/normalized.rs" "${libs[@]}" \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" -o "$TMPDIR/normalized"
"$TMPDIR/normalized" --test-threads=1 >"$TMPDIR/normalized.log"
cmp "$TMPDIR/normalized.txt" "$Q/oracle/normalized.txt"
