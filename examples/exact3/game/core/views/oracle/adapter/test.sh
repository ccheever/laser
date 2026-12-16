#!/bin/bash
set -euo pipefail
cd "$TMPDIR"
source "$VIEWS/oracle/adapter/provider.sh"
python3 "$VIEWS/oracle/adapter/overlay.py"
bun --version > "$TMPDIR/bun-version"
export VIEWS_ABI="$TMPDIR/tracked.rs" VIEWS_TRACK="$VIEWS/oracle/adapter/track.rs" RUSTFLAGS="-Lnative=$TMPDIR"
export CARGO_TARGET_DIR="$TMPDIR/integrated-target" CARGO_PROFILE_DEV_DEBUG=0 RUST_TEST_THREADS=2
python3 "$VIEWS/oracle/adapter/discard.py" | tee discarded
python3 "$VIEWS/oracle/adapter/track.py"
cd "$TMPDIR/integrated/game"
cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/adapter.jsonl" || {
    python3 -c 'import json,sys; [print(a["message"]["rendered"]) for a in map(json.loads,sys.stdin) if "message" in a]' < "$TMPDIR/adapter.jsonl"
    exit 1
}
libs=()
while IFS= read -r arg; do libs+=("$arg"); done < <(python3 "$VIEWS/oracle/libs.py" "$TMPDIR/adapter.jsonl")
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 "$VIEWS/oracle/adapter/probe.rs" \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "${libs[@]}" -Lnative="$TMPDIR" -o "$TMPDIR/probe"
(cd "$TMPDIR" && python3 "$VIEWS/oracle/adapter/bypass.py" "$TMPDIR/probe" | tee bypass.log)
"$TMPDIR/probe" turns > "$TMPDIR/turns.k"
if [[ ${1:-check} != adapter ]]; then cmp "$TMPDIR/turns.rust" "$TMPDIR/turns.k"; fi
for package in exact-game-core exact-game-camera; do
    cargo test --offline --locked -p "$package" > "$TMPDIR/$package.log" 2>&1 || {
        tail -65 "$TMPDIR/$package.log"
        exit 1
    }
    grep '^test result:' "$TMPDIR/$package.log"
done
source "$VIEWS/oracle/adapter/render.sh"
