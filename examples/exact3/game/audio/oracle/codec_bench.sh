#!/usr/bin/env bash
# Supplementary: five alternating stock/overlay pairs of oracle/codec_bench.rs.
# Run after ./check.sh, with the same environment. Prints one line per run.
set -euo pipefail
cd "$(dirname "$0")/.."
S="${CARGO_TARGET_DIR:?}/game-audio"
for variant in stock overlay; do
    root=$CARGO_TARGET_DIR
    if [[ $variant == overlay ]]; then root=$S/target; fi
    deps=(-L "dependency=$S")
    for d in "$root"/debug/build/*/*/out; do deps+=(-L "dependency=$d"); done
    for dep in core audio; do
        deps+=(--extern "exact_game_$dep=$(cat "$S/$variant-$dep.path")")
    done
    rustc --edition 2021 -O "${deps[@]}" oracle/codec_bench.rs -o "$S/codec-$variant"
done
for pair in 1 2 3 4 5; do
    for variant in stock overlay; do
        "$S/codec-$variant" | sed "s/^/$pair $variant /"
    done
done
