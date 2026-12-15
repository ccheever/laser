#!/usr/bin/env bash
set -euo pipefail
export TMPDIR="$S"
cp oracle/profile.rs "$S/profile.rs"
(cd "$S/overlay/game"; CARGO_TARGET_DIR="$S/target" RUSTFLAGS="-Ldependency=$S --extern audio_ffi=$S/libaudio_ffi.rlib" cargo build --release --message-format=json --offline --locked -p exact-game-audio) | python3 oracle/paths.py overlay-release
for profile in debug release; do
    for variant in stock overlay; do
        key=$variant
        root=$CARGO_TARGET_DIR
        flags=(-Cdebug-assertions=yes)
        if [[ $variant == overlay ]]; then root=$S/target; fi
        if [[ $profile == release ]]; then
            flags=(-Cdebug-assertions=no)
            if [[ $variant == stock ]]; then key=release; else key=overlay-release; fi
        fi
        deps=(-L "dependency=$S")
        for d in "$root/$profile"/build/*/*/out; do deps+=(-L "dependency=$d"); done
        for dep in core audio; do
            deps+=(--extern "exact_game_$dep=$(cat "$S/$key-$dep.path")")
        done
        (cd "$R"; rustc --edition 2021 -O -Coverflow-checks=yes "${flags[@]}" "${deps[@]}" "$S/profile.rs" -o "$S/profile")
        "$S/profile" >"$S/$variant-$profile.profile"
    done
done
for profile in debug release; do
    diff -u "$S/stock-$profile.profile" "$S/overlay-$profile.profile"
done
