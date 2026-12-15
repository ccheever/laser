#!/usr/bin/env bash
# Negative control. Only this second copy of the generated ABI has a
# selectable early return at every ga_ entry. Successful compilation and
# execution are required before a different observation counts.
set -euo pipefail
D="$S/bypass"
mkdir -p "$D"
export K_BINDINGS="$D/bindings.rs"
python3 oracle/bypass.py build
RUSTC_BOOTSTRAP=audio_ffi rustc -Cstrip=debuginfo --edition 2021 --crate-type rlib --crate-name audio_ffi -O oracle/adapter/const.rs -L "native=$S" -l static=audio -o "$D/libaudio_ffi.rlib"
deps=(-L "dependency=$D")
for d in "$S/target/debug"/build/*/*/out; do deps+=(-L "dependency=$d"); done
for dep in core data math; do
    deps+=(--extern "exact_game_$dep=$(cat "$S/overlay-$dep.path")")
done
CARGO_PKG_NAME=exact-game-audio rustc -Cstrip=debuginfo --edition 2021 --crate-name exact_game_audio --crate-type rlib \
    -Cdebug-assertions=yes -Coverflow-checks=yes "${deps[@]}" --extern "audio_ffi=$D/libaudio_ffi.rlib" \
    "$S/overlay/game/audio/src/lib.rs" -o "$D/libexact_game_audio.rlib"
export CARGO_PKG_NAME=exact-game-audio
rustc -Cstrip=debuginfo --edition 2021 --test --crate-name exact_game_audio -Cdebug-assertions=yes -Coverflow-checks=yes \
    "${deps[@]}" --extern "audio_ffi=$D/libaudio_ffi.rlib" "$S/overlay/game/audio/src/lib.rs" -o "$D/unit"
tests=(audio edges heard host limits work)
for t in "${tests[@]}"; do
    rustc -Cstrip=debuginfo --edition 2021 --test -Copt-level=1 -Cdebug-assertions=yes -Coverflow-checks=yes \
        "${deps[@]}" --extern "exact_game_audio=$D/libexact_game_audio.rlib" "$R/tests/$t.rs" -o "$D/$t"
done
rustc -Cstrip=debuginfo --edition 2021 --test -Cdebug-assertions=yes "${deps[@]}" \
    --extern "exact_game_audio=$D/libexact_game_audio.rlib" oracle/round3.rs -o "$D/public"
python3 oracle/bypass.py run public unit "${tests[@]}"
