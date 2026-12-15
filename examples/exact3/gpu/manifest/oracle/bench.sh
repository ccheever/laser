#!/usr/bin/env bash
set -eu
if [[ ! -s "$S/vectors" ]]; then bash oracle/record.sh >&2; fi
cargo build --manifest-path "$R/Cargo.toml" --offline --locked --release -p exact-gpu-manifest -p exact-gpu-device
lib=$CARGO_TARGET_DIR/release
clang -O2 -c oracle/peak.c -o "$S/peak.o"
rustc -O -C link-arg="$S/peak.o" --edition 2024 oracle/bench.rs -L dependency="$lib/deps" --extern exact_gpu_manifest="$lib/libexact_gpu_manifest.rlib" -L "$S" -lstatic=gm -o "$S/bench"
PYTHONPATH=oracle python3 - <<'PY'
from vectors import S, vectors
data=next(b for op,_,_,err,b,_ in vectors() if op==24 and not err and b[12:20]==(2).to_bytes(8,'little'))
(S/'two-metal').write_bytes(data)
PY
echo 'pair,language,bytes,ns_per_1000,peak_KiB'
for pair in 1 2 3; do
    order="Rust K"
    if [[ $pair == 2 ]]; then order="K Rust"; fi
    for lang in $order; do
        printf '%s,%s,' "$pair" "$lang"
        "$S/bench" "$lang"
    done
done
