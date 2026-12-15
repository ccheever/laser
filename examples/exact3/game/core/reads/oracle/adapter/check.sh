#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
out=$PWD
export READ_ABI="$out/abi/reads.rs" RUSTFLAGS="-Lnative=$out"
export CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0 RUST_TEST_THREADS=2
python3 -B "$here/overlay.py"
cd integrated/game
pinned=$(python3 -c 'import json;print(json.load(open("../package.json"))["packageManager"].split("@")[1])')
if [[ -n ${BUN:-} ]]; then
    export PATH="$(dirname "$BUN"):$PATH"
elif [[ -x "$HOME/.bun-$pinned/bin/bun" ]]; then
    export PATH="$HOME/.bun-$pinned/bin:$PATH"
fi
bun --version > "$out/bun-version"
test_package() {
    local log="$out/$1.log"
    shift
    cargo test --offline --locked "$@" > "$log" 2>&1 || {
        tail -45 "$log"
        return 1
    }
    grep '^test result:' "$log"
}
cargo check --offline --locked --release --target wasm32-unknown-unknown -p exact-game-core > "$out/adapter-wasm.log" 2>&1 || {
    tail -45 "$out/adapter-wasm.log"
    exit 1
}
test_package core -p exact-game-core
test_package drift -p exact-game-drift
test_package assigned-lib -p exact-game-core --lib -- --test-threads=1 --nocapture read::
test_package assigned-suite -p exact-game-core --test suite -- --test-threads=1 --nocapture before:: marks:: present_reads::
test_package timings --release -p exact-game-core --test suite -- --ignored --test-threads=1 --nocapture marks::measure present_reads::scope_timing_bars
cd "$out"
python3 -B "$here/bypass.py"
