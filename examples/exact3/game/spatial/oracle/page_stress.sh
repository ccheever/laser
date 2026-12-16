#!/bin/bash
# Optional post-check comparison. The private test build sees the owner's
# used counter so it can exercise an exhausted packed address space cheaply.
set -euo pipefail
: "${CARGO_TARGET_DIR:?}" "${RUST_TREE:?}"
dir="$(cd "$CARGO_TARGET_DIR/spatial-run" && pwd)"
here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "$dir/page-stress.XXXXXX")"
cp "$dir/private/adapter/"*.rs "$work/"
cp -R "$dir/private/adapter/private_entries" "$work/"
cat "$here/page_stress.rs" >>"$work/overlap.rs"
cd "$RUST_TREE/game"
CARGO_PKG_NAME=exact-game-spatial rustc --edition 2021 -O --test -A warnings \
  "@$dir/release.args" -L "dependency=$dir/glue" --extern "game_k=$dir/glue/libgame_k.rlib" \
  "$work/lib.rs" -o "$work/test"
"$work/test" overlap::migration_and_cross_page_order --exact --nocapture | tee "$dir/page-stress.log"
grep -q '^test overlap::migration_and_cross_page_order ... ok' "$dir/page-stress.log"
