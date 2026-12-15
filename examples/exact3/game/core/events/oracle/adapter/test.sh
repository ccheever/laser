#!/bin/bash
set -euo pipefail
out=$TMPDIR
if [[ -x "$HOME/.bun-1.4.5/bin/bun" ]]; then export PATH="$HOME/.bun-1.4.5/bin:$PATH"; fi
python3 "$E/oracle/adapter/overlay.py" "$out/integrated"
export CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
cd "$out/integrated/game"
run_suite() {
    local name=$1
    shift
    cargo test --offline --locked "$@" >"$out/$name.log" 2>&1 || {
        tail -65 "$out/$name.log"
        exit 1
    }
    grep '^test result:' "$out/$name.log"
}
export RUSTFLAGS="-Lnative=$out"
run_suite core -p exact-game-core
run_suite dependent -p exact-game-input
run_suite delivery -p exact-game-core --release --test development_delivery -- --include-ignored
export RUSTFLAGS="-Lnative=$out --cfg exact_game_two_contacts"
run_suite slots -p exact-game-core --test suite held::
