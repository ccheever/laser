set -euo pipefail
export QUEUE_ABI="$TMPDIR/abi/queue.rs"
build_probe() {
    local libs=() lib
    cd "$2/game"
    cargo build --jobs 1 --offline --locked -p exact-game-core --message-format=json >"$TMPDIR/$1.libs"
    while IFS= read -r lib; do libs+=("$lib"); done < <(python3 -c 'import json,sys,os
for d in sorted({os.path.dirname(f) for j in map(json.loads,sys.stdin) for f in j.get("filenames",[])}):
    print("-Ldependency="+d)' < "$TMPDIR/$1.libs")
    rustc --edition 2021 "$Q/oracle/bypass.rs" "${libs[@]}" \
        --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
        -Lnative="$TMPDIR" -o "$TMPDIR/$1"
}
build_probe original "$RUST_TREE"
export CARGO_TARGET_DIR="$TMPDIR/adapt-target" CARGO_PROFILE_DEV_DEBUG=0 RUSTFLAGS="-Lnative=$TMPDIR"
build_probe integrated "$TMPDIR/adapter"
cd "$TMPDIR"
python3 "$Q/oracle/skip.py" | tee bypass.log
