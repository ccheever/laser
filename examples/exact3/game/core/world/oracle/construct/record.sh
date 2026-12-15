#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/construct"
cd "$out/construct"
cat "$RUST_TREE/game/core/tests/boundary.rs" "$here/seed.rs" > boundary.rs
printf "mod boundary;\n" > bypass.rs
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test -C overflow-checks=yes \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/construct/bypass.rs" -o "$out/construct/record"
cd "$out/construct"
./record boundary::constructors_follow_registration --exact --test-threads=1 > rust.log 2>&1 || { tail -18 rust.log; exit 1; }
grep '^test result:' rust.log
