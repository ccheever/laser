set -euo pipefail
export QUEUE_ABI="$TMPDIR/abi/queue.rs" CARGO_TARGET_DIR="$TMPDIR/comparison"
export RUSTFLAGS="--cfg exact_game_two_contacts" CARGO_PROFILE_DEV_DEBUG=0
cd "$RUST_TREE/game"
cargo build --jobs 1 --offline --locked -p exact-game-core --message-format=json >"$TMPDIR/libs-generated"
libs=()
while IFS= read -r lib; do libs+=("$lib"); done < <(python3 -c 'import json,sys,os
for d in sorted({os.path.dirname(f) for j in map(json.loads,sys.stdin) for f in j.get("filenames",[])}):
    print("-Ldependency="+d)' < "$TMPDIR/libs-generated")
rustc --edition 2021 -O -C overflow-checks=yes "$Q/oracle/generated.rs" "${libs[@]}" \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    -Lnative="$TMPDIR" -lstatic=queue -o "$TMPDIR/generated"
cd "$TMPDIR"
./generated | tee generated.log
