#!/usr/bin/env bash
set -eu
if [[ ! -s "$S/vectors" ]]; then bash oracle/record.sh >&2; fi
cargo build --manifest-path "$R/Cargo.toml" --offline --locked --release -p exact-gpu-manifest -p exact-gpu-device
lib=$CARGO_TARGET_DIR/release
rustc -O --edition 2024 oracle/bench.rs -L dependency="$lib/deps" --extern exact_gpu_manifest="$lib/libexact_gpu_manifest.rlib" -L "$S" -lstatic=gm -o "$S/bench"
PYTHONPATH=oracle python3 - <<'PY'
from vectors import S, vectors
data=next(b for op,_,_,err,b,_ in vectors() if op==24 and not err and b[12:20]==(2).to_bytes(8,'little'))
(S/'two-metal').write_bytes(data)
PY
python3 oracle/bench.py
