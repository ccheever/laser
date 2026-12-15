#!/bin/bash
set -euo pipefail
out=$1
here=$(cd "$(dirname "$0")" && pwd -P)
cd "$RUST_TREE/game"
cargo build --offline --locked --release -p exact-game-core -p exact-game-store --message-format=json > "$out/libs.jsonl"
mapfile -t libs < <(python3 "$here/libs.py" "$out/libs.jsonl")
cp core/src/outbox.rs "$here/bench.rs" "$out/"
lib="$CARGO_TARGET_DIR/release"
GC_ABI="$out/abi/gc.rs" GC_ADAPTER="$here/adapter/outbox.rs" rustc --edition 2021 \
    -O -C overflow-checks=yes -C codegen-units=1 "${libs[@]}" -Lnative="$out" -lstatic=gc \
    --extern exact_game_core="$lib/libexact_game_core.rlib" \
    --extern exact_game_store="$lib/libexact_game_store.rlib" "$out/bench.rs" -o "$out/bench"
cd "$out"
python3 - <<'PY'
import subprocess
print('cue-8000,pair,first,rust_ns,k_ns,rust_peak_kib,k_peak_kib,count,digest,checksum,control_rust_ns')
for i in range(7):
    order = ['rust', 'k'][::1 if i % 2 == 0 else -1]
    result = {a: subprocess.check_output(['./bench', a], text=True).split() for a in order}
    rust, k = result['rust'], result['k']
    control = subprocess.check_output(["./bench", "rust"], text=True).split()
    assert rust[2:] == k[2:] == control[2:]
    print('8_ticks', i, order[0], rust[0], k[0], rust[1], k[1], *rust[2:], control[0], sep=',')
PY
