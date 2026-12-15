#!/usr/bin/env bash
set -euo pipefail
out=$1
pin=$(python3 -c 'import json, os; print(json.load(open(os.path.join(os.environ["RUST_TREE"],"package.json")))["packageManager"].split("@")[1])')
if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
bun --version > "$out/bun-version"
export HISTORY_ABI="$out/tracked.rs" CARGO_TARGET_DIR="$out/adapter-target" CARGO_PROFILE_DEV_DEBUG=0
export RUST_TEST_THREADS=2
export RUSTFLAGS="-Lnative=$out" RUSTDOCFLAGS="-Lnative=$out"
python3 "$(dirname "$0")/overlay.py" "$out"
python3 "$(dirname "$0")/content.py" "$out"
python3 "$(dirname "$0")/audit.py" "$out"
# Run the two original suites with the exact production bindings. The
# public API and ABI must contain no audit helpers or bypass switches.
cp "$out/lib-before-audit.rs" "$out/integrated/game/core/src/lib.rs"
export HISTORY_ABI="$out/abi/history.rs"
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
export HISTORY_ABI="$out/abi/history.rs"
rustc --edition 2021 -O -Lnative=. --crate-type cdylib integrated/game/core/examples/physics_baseline.rs -o physics.so
python3 - <<'PY'
import ctypes
import subprocess
from pathlib import Path
run = ctypes.CDLL('./physics.so').run
run.argtypes = [ctypes.c_uint32]
run.restype = ctypes.c_uint64
cases = [row.split() for row in Path('vectors.txt').read_text().splitlines() if row.startswith('physics ')]
for _, n, expected in cases:
    assert run(int(n)) == int(expected)
print('adapter physics', len(cases))
source = Path('integrated/game/core/examples/physics_baseline.rs').read_text()
call = 'history::gc_physics_baseline(ticks).unwrap()'
assert source.count(call) == 1
Path('bypass.rs').write_text(source.replace(call, '0'))
subprocess.run(['rustc', '--edition=2021', '-O', '-Lnative=.', '--crate-type', 'cdylib',
                'bypass.rs', '-o', 'bypass.so'], check=True)
skip = ctypes.CDLL('./bypass.so').run
skip.argtypes = run.argtypes
skip.restype = run.restype
assert any(skip(int(n)) != int(expected) for _, n, expected in cases)
print('Rejected native bypass gc_physics_baseline')
PY
