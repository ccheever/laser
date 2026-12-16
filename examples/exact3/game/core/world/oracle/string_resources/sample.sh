#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
cd "$out/string_resources"
work=$PWD
mapfile -t libs < "$out/libs"
"$LASER" build sample.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libsample.a > build.log
sed '/^components!/q' "$here/record.rs" > sample.rs
cat "$here/sample.rs" >> sample.rs
(
    cd "$RUST_TREE/game"
    CARGO_PKG_NAME=exact-game-core GC_ABI="$work/abi/sample.rs" rustc --edition 2021 \
        -O -C overflow-checks=yes -C codegen-units=1 --crate-name string_resources \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
        "${libs[@]}" -Lnative="$work" -lstatic=sample "$work/sample.rs" -o "$work/sample"
)
./sample | tee sample.json
