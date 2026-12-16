#!/bin/bash
# Use a fresh output from ./check.sh build. Neither tree contains probes.
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
out=$(cd "$1" && pwd -P)
here=$(cd "$(dirname "$0")" && pwd -P)
export GC_ABI="$out/abi/gc.rs" CARGO_ENCODED_RUSTFLAGS="-L$out"
python3 "$here/../../oracle/adapter/overlay.py" "$out"
python3 "$here/adapter/overlay.py" "$out"
for arm in rust k; do
    export CARGO_TARGET_DIR="$out/bench-$arm"
    lib="$CARGO_TARGET_DIR/release"
    if [[ $arm == rust ]]; then
        cd "$RUST_TREE/game"
    else
        cd "$out/integrated/game"
        cargo build --offline --locked --release -p exact-game-data
        RUSTC_BOOTSTRAP=gc_names rustc --edition 2021 -O --crate-name gc_names --crate-type rlib \
            --extern exact_game_data="$lib/libexact_game_data.rlib" \
            "$here/adapter/names.rs" -o "$out/libgc_names.rlib"
    fi
    cargo build --offline --locked --release -p exact-game-core --message-format=json > "$out/$arm.jsonl"
    libs=()
    while IFS= read -r path; do libs+=("$path"); done < <(python3 "$here/libs.py" "$out/$arm.jsonl")
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "${libs[@]}" -L"$out" \
        --extern exact_game_core="$lib/libexact_game_core.rlib" "$here/record_bench.rs" -o "$out/$arm"
done
cd "$out"
python3 - <<'PY'
import os
import subprocess
import sys

def sample(arm):
    with subprocess.Popen(['./' + arm], stdout=subprocess.PIPE) as child:
        ns, digest = child.stdout.read().decode().split()
        _, status, usage = os.wait4(child.pid, 0)
        child.returncode = os.waitstatus_to_exitcode(status)
        assert child.returncode == 0
    return ns, usage.ru_maxrss // (1024 if sys.platform == 'darwin' else 1), digest

print('pair,first,rust_ns,k_ns,rust_peak_kib,k_peak_kib,control_rust_ns,digest')
for i in range(7):
    order = ['rust','k'][::1 if i%2 == 0 else -1]
    result = {arm: sample(arm) for arm in order}
    a, b, c = result['rust'], result['k'], sample('rust')
    assert a[2] == b[2] == c[2]
    print(i, order[0], a[0], b[0], a[1], b[1], c[0], a[2], sep=',')
PY
