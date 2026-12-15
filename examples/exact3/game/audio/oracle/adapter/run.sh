#!/bin/bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
export TMPDIR="$S"
export K_BINDINGS="$S/abi/audio.rs"
if [[ ! -d "$S/overlay" ]]; then cp -a --reflink=auto "$RUST_TREE" "$S/overlay"; fi
export CONST_BRIDGE="$PWD/oracle/adapter/const.rs"
export DISPATCH="$PWD/oracle/adapter/dispatch.rs"
python3 oracle/adapter/overlay.py
diff -r "$R/tests" "$S/overlay/game/audio/tests"
diff -r "$R/../music" "$S/overlay/game/music"
cd "$S/overlay/game"
export CARGO_TARGET_DIR="$S/target"
RUSTC_BOOTSTRAP=audio_ffi rustc --edition=2021 --crate-type rlib --crate-name audio_ffi -O "$CONST_BRIDGE" -L "native=$S" -l static=audio -o "$S/libaudio_ffi.rlib"
rustc --edition=2021 "$DISPATCH" --extern audio_ffi="$S/libaudio_ffi.rlib" -o "$S/dispatch"
"$S/dispatch"
export RUSTFLAGS="-Ldependency=$S --extern audio_ffi=$S/libaudio_ffi.rlib" RUSTDOCFLAGS="-Ldependency=$S --extern audio_ffi=$S/libaudio_ffi.rlib"
touch audio/src/lib.rs
cargo test --offline --locked --no-fail-fast -p exact-game-audio -p exact-game-music >"$S/integrated.log" 2>&1 || { tail -60 "$S/integrated.log"; exit 1; }
grep 'test result' "$S/integrated.log"
cargo run --offline --locked -p exact-game-audio --example audio_digest >"$S/overlay-example.log"
cmp "$S/reference-example.log" "$S/overlay-example.log"
