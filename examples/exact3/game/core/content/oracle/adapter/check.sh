#!/bin/bash
set -euo pipefail
if [[ -x "$HOME/.bun-1.4.5/bin/bun" ]]; then export PATH="$HOME/.bun-1.4.5/bin:$PATH"; fi
export CONTENT_ABI="$PWD/abi/content.rs" RUSTFLAGS="-Lnative=$PWD"
# Run the additional K reader checks with the stock rlib before the overlay.
rustc --edition 2021 -O -Cdebug-assertions=yes "${libs[@]}" \
    --extern "exact_game_core=$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    -Lnative="$TMPDIR" -lstatic=content "$GROUP/oracle/codecs.rs" -o "$TMPDIR/codecs"
"$TMPDIR/codecs" | tee "$TMPDIR/codecs.count"
export CARGO_TARGET_DIR="$PWD/adapter-target" CARGO_PROFILE_DEV_DEBUG=0
python3 "$GROUP/oracle/adapter/overlay.py"
export CONTENT_ABI="$PWD/abi/traced.rs"
cd integrated/game
: > "$TMPDIR/content.calls"
for package in exact-game-core exact-game-scene; do
    cargo test --offline --locked -p "$package" -- --test-threads=2 > "$TMPDIR/$package.log" 2>&1 || {
        tail -45 "$TMPDIR/$package.log"
        exit 1
    }
    grep '^test result:' "$TMPDIR/$package.log"
done
cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/artifacts"
mapfile -t libs < <(python3 -c 'import sys,json,os;print(*sorted({"-Ldependency="+os.path.dirname(f) for l in sys.stdin for f in json.loads(l).get("filenames",[])}),sep="\n")' < "$TMPDIR/artifacts")
libs+=("-Lnative=$TMPDIR")
. "$GROUP/oracle/harvest.sh"
"$TMPDIR/reference" > "$TMPDIR/adapter-vectors"
cmp "$TMPDIR/adapter-vectors" "$TMPDIR/vectors"
(cd "$TMPDIR"; python3 "$GROUP/oracle/adapter/skip.py")
