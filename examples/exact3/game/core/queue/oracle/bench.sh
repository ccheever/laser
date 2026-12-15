set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
export QUEUE_ABI="$TMPDIR/abi/queue.rs"
python3 "$Q/oracle/tree.py" adapter
build_arm() {
    local arm=$1
    cd "$2/game"
    export CARGO_TARGET_DIR="$TMPDIR/build-$arm"
    cargo build --jobs 1 --offline --locked --release -p exact-game-core --message-format=json >"$TMPDIR/libs-$arm"
    libs=()
    while IFS= read -r lib; do libs+=("$lib"); done < <(python3 -c 'import json,sys,os
for d in sorted({os.path.dirname(f) for j in map(json.loads,sys.stdin) for f in j.get("filenames",[])}):
    print("-Ldependency="+d)' < "$TMPDIR/libs-$arm")
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "$Q/oracle/bench.rs" "${libs[@]}" \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
        -Lnative="$TMPDIR" -o "$TMPDIR/$arm"
}
build_arm rust "$RUST_TREE"
export RUSTFLAGS="-Lnative=$TMPDIR"
build_arm k "$TMPDIR/adapter"
cd "$TMPDIR"
python3 "$Q/oracle/bench.py" | tee paired.csv
