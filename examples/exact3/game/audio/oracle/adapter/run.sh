#!/bin/bash
source "$LANE_ROOT/lane-env.sh"
set -euo pipefail
export S="$LANE_ROOT/scratch/audio" R="$LANE_ROOT/rust/game/audio" TMPDIR="$LANE_ROOT/scratch"
export K_BINDINGS="$S/abi/audio.rs"
if [[ ! -d "$S/overlay" ]]; then cp -a --reflink=auto "$LANE_ROOT/rust" "$S/overlay"; fi
python3 oracle/adapter/overlay.py
diff -r "$R/tests" "$S/overlay/game/audio/tests"
diff -r "$R/../music" "$S/overlay/game/music"
cd "$S/overlay/game"
export CARGO_TARGET_DIR="$S/target"
rustc --edition=2021 --crate-type rlib --crate-name audio_ffi -O "$K_BINDINGS" -L "native=$S" -l static=audio -o "$S/libaudio_ffi.rlib"
export RUSTFLAGS="-Ldependency=$S --extern audio_ffi=$S/libaudio_ffi.rlib" RUSTDOCFLAGS="-Ldependency=$S --extern audio_ffi=$S/libaudio_ffi.rlib"
touch audio/src/lib.rs
cargo test --offline --locked --no-fail-fast -p exact-game-audio -p exact-game-music >"$S/integrated.log" 2>&1 || { tail -60 "$S/integrated.log"; exit 1; }
grep 'test result' "$S/integrated.log"
