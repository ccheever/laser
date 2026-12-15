#!/bin/bash
set -euo pipefail
out=$TMPDIR
python3 "$E/oracle/adapter/skip.py" bindings
export EVENTS_ABI="$out/checked.rs"
bash "$E/oracle/adapter/standalone.sh"
python3 "$E/oracle/adapter/overlay.py" "$out/integrated"
export CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
cd "$out/integrated/game"
run_suite() {
    local name=$1
    shift
    cargo test --offline --locked --message-format=json "$@" >"$out/$name.log" 2>&1 || {
        tail -65 "$out/$name.log"
        exit 1
    }
    grep '^test result:' "$out/$name.log"
}
export RUSTFLAGS="-Lnative=$out"
run_suite core -p exact-game-core
python3 "$E/oracle/compile.py" "$out/core.log" --test -Lnative="$out" "$E/oracle/queries.rs" -o "$out/adapter-queries"
python3 "$E/oracle/adapter/compare.py"
run_suite dependent -p exact-game-input
run_suite delivery -p exact-game-core --release --test development_delivery -- --include-ignored
export RUSTFLAGS="-Lnative=$out --cfg exact_game_two_contacts"
run_suite slots -p exact-game-core --test suite held::
python3 "$E/oracle/adapter/skip.py" probe
