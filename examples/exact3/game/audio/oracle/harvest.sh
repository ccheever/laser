#!/bin/bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
export TMPDIR="$S"
here=$PWD
(cd "$R"; cargo build --message-format=json --offline --locked -p exact-game-audio) | python3 oracle/paths.py stock
(cd "$S/overlay/game"; CARGO_TARGET_DIR="$S/target" RUSTFLAGS="-Ldependency=$S --extern audio_ffi=$S/libaudio_ffi.rlib" cargo build --message-format=json --offline --locked -p exact-game-audio) | python3 oracle/paths.py overlay
export CARGO_PKG_NAME=exact-game-audio
cd "$R"
for variant in stock overlay; do
    target="$CARGO_TARGET_DIR/debug"
    if [[ "$variant" == overlay ]]; then target="$S/target/debug"; fi
    deps=(-L "dependency=$S" -L "dependency=$target/deps")
    for d in "$target"/build/*/*/out; do deps+=(-L "dependency=$d"); done
    # Cargo --message-format names the exact output used for this build.
    for dep in core audio; do
        file=$(cat "$S/$variant-$dep.path")
        if [[ $dep == audio ]]; then audio="$file"; else deps+=(--extern "exact_game_core=$file"); fi
    done
    cp "$here/oracle/probe.rs" "$S/probe.rs"
    rustc --edition 2021 -O -Cdebug-assertions=yes -Coverflow-checks=yes "${deps[@]}" \
        --extern "exact_game_audio=$audio" "$S/probe.rs" -o "$S/probe"
    "$S/probe" "$S/$variant.pcm" > "$S/$variant.probes"
    mkdir -p "$S/$variant-traces"
    rustc --edition 2021 --crate-name ga_observe --crate-type rlib -O -Cdebug-assertions=yes \
        "${deps[@]}" --extern "reference=$audio" "$here/oracle/harvest.rs" -o "$S/libga_observe.rlib"
    for name in audio edges heard host limits work; do
        export GA_TRACE="$S/$variant-traces/$name.txt"
        : >"$GA_TRACE"
        rustc --edition 2021 --test -Cdebug-assertions=yes -Coverflow-checks=yes \
          "${deps[@]}" --extern "exact_game_audio=$S/libga_observe.rlib" "tests/$name.rs" -o "$S/trace-$name"
        "$S/trace-$name" --test-threads=1 >"$S/$variant-$name.log" || { tail -24 "$S/$variant-$name.log"; exit 1; }
        grep 'test result' "$S/$variant-$name.log"
    done
done
diff -qr "$S/stock-traces" "$S/overlay-traces"
cmp "$S/stock.pcm" "$S/overlay.pcm"
cmp "$S/stock.probes" "$S/overlay.probes"
