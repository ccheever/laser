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
    rustc --edition 2021 "${deps[@]}" oracle/round3.rs -o "$S/round3-$variant"
    if [[ $variant == stock ]]; then
        rustc --edition 2021 --test "${deps[@]}" oracle/round3.rs -o "$S/round3-tests"
        "$S/round3-tests"
    fi
    "$S/round3-$variant" | sed -E 's/say: 0x[0-9a-f]+/say: ADDRESS/g' >"$S/$variant.round3"
    rustc --edition 2021 "${deps[@]}" oracle/scenes.rs -o "$S/scenes-$variant"
    "$S/scenes-$variant" >"$S/$variant.scenes"
done
diff -u "$S/stock.round3" "$S/overlay.round3"
cmp "$S/stock.scenes" "$S/overlay.scenes"
if [[ ${AUDIO_SCENES_WRITE:-0} == 1 ]]; then cp "$S/stock.scenes" oracle/scenes.lsrk; fi
cmp oracle/scenes.lsrk "$S/stock.scenes"
