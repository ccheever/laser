#!/bin/bash
set -euo pipefail
# Follow the installation convention specified by game/web/bun-pin.mjs.
bun_version=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["packageManager"].split("@")[1])' "$RUST_TREE/package.json")
bun_dir=${BUN_BIN_DIR:-"$HOME/.bun-$bun_version/bin"}
if [[ -x "$bun_dir/bun" ]]; then export PATH="$bun_dir:$PATH"; fi
export CONTENT_ABI="$PWD/abi/content.rs" CARGO_ENCODED_RUSTFLAGS="-Lnative=$PWD"
# Run the additional K reader checks with the stock rlib before the overlay.
rustc --edition 2021 -O -Cdebug-assertions=yes "${libs[@]}" \
    --extern "exact_game_core=$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    -Lnative="$TMPDIR" -lstatic=content "$GROUP/oracle/codecs.rs" -o "$TMPDIR/codecs"
"$TMPDIR/codecs" | tee "$TMPDIR/codecs.count"
export CARGO_TARGET_DIR="$PWD/adapter-target" CARGO_PROFILE_DEV_DEBUG=0
python3 "$GROUP/oracle/adapter/overlay.py"
# Check the release-only Rust paths with the uninstrumented declarations.
# This type check does not link the native archive into a Wasm game.
if [[ $(cat "$TMPDIR/bake-probe.count") != 0 ]]; then
    (cd integrated/game && cargo check --offline --locked --target wasm32-unknown-unknown \
        --release -p exact-game-core --lib) > "$TMPDIR/wasm-core.log" 2>&1 || {
        tail -45 "$TMPDIR/wasm-core.log"
        exit 1
    }
    echo "Release Wasm core adapter type check passed"
    (cd "$TMPDIR"; python3 "$GROUP/oracle/adapter/game.py")
fi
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
. "$GROUP/oracle/adapter/checkpoint.sh"
python3 "$GROUP/repro/checkpoint.py" "$TMPDIR"
cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/artifacts"
libs=()
while IFS= read -r item; do libs+=("$item"); done < <(python3 -c 'import sys,json,os;print(*sorted({"-Ldependency="+os.path.dirname(f) for l in sys.stdin for f in json.loads(l).get("filenames",[])}),sep="\n")' < "$TMPDIR/artifacts")
libs+=("-Lnative=$TMPDIR")
CONTENT_ADAPTER=1 . "$GROUP/oracle/harvest.sh"
"$TMPDIR/reference" > "$TMPDIR/adapter-vectors"
cmp "$TMPDIR/adapter-vectors" "$TMPDIR/vectors"
. "$GROUP/oracle/adapter/dependent.sh"
(cd "$TMPDIR"; python3 "$GROUP/oracle/adapter/skip.py")
