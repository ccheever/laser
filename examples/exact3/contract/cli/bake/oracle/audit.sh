#!/usr/bin/env bash
set -eu
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
python3 join.py > bake.lsrk
cp vendor/base/text.lsrk text.lsrk
"$LASER" build bake.lsrk --release --lean --target=wasm32 --wasm-export laser_cli_midi_shape --wasm-export laser_cli_activities_shape -o bake.wasm
node oracle/wasm.js oracle/vectors.tsv
