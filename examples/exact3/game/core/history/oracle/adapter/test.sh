#!/usr/bin/env bash
set -euo pipefail
out=$1
pin=$(python3 -c 'import json, os; print(json.load(open(os.path.join(os.environ["RUST_TREE"],"package.json")))["packageManager"].split("@")[1])')
if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
bun --version > "$out/bun-version"
export HISTORY_ABI="$out/abi/history.rs" CARGO_TARGET_DIR="$out/adapter-target" CARGO_PROFILE_DEV_DEBUG=0
export RUST_TEST_THREADS=2
export RUSTFLAGS="-Lnative=$out" RUSTDOCFLAGS="-Lnative=$out"
python3 "$(dirname "$0")/overlay.py" "$out"
cd "$out/integrated/game"
for package in exact-game-core exact-game-drift; do
    cargo test --offline --locked -p "$package" > "$out/$package.log" 2>&1 || {
        tail -65 "$out/$package.log"
        exit 1
    }
    grep '^test result:' "$out/$package.log"
done
# Exercise the exact exported example body at run time, including the ABI.
cd "$out"
rustc --edition 2021 -O -Lnative=. --crate-type cdylib integrated/game/core/examples/physics_baseline.rs -o physics.so
python3 - <<'PY'
import ctypes
from pathlib import Path
run = ctypes.CDLL('./physics.so').run
run.argtypes = [ctypes.c_uint32]
run.restype = ctypes.c_uint64
cases = [row.split() for row in Path('vectors.txt').read_text().splitlines() if row.startswith('physics ')]
for _, n, expected in cases:
    assert run(int(n)) == int(expected)
print('adapter physics', len(cases))
PY
