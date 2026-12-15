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
    rustc --edition 2021 -O -Cdebug-assertions=yes -Coverflow-checks=yes "${deps[@]}" oracle/generated.rs -o "$S/generated-$variant"
done
"$S/generated-overlay" 1000000 "$S/generated-stock" | tee "$S/generated.log"
