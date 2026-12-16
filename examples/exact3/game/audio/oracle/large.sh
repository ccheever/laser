#!/usr/bin/env bash
set -euo pipefail
for variant in stock overlay; do
    root=$CARGO_TARGET_DIR
    if [[ $variant == overlay ]]; then root=$S/target; fi
    deps=(-L "dependency=$S")
    for d in "$root"/debug/build/*/*/out; do deps+=(-L "dependency=$d"); done
    for dep in core audio; do
        deps+=(--extern "exact_game_$dep=$(cat "$S/$variant-$dep.path")")
    done
    rustc --edition 2021 -O -Cdebug-assertions=yes -Coverflow-checks=yes "${deps[@]}" oracle/large.rs -o "$S/large-$variant"
    "$S/large-$variant" >"$S/$variant.large"
done
diff -u "$S/stock.large" "$S/overlay.large"
if grep PANIC "$S/stock.large"; then exit 1; fi
cat "$S/stock.large"
