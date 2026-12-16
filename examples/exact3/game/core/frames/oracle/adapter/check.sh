#!/usr/bin/env bash
set -euo pipefail
out=$PWD
script=$(cd "$(dirname "$0")" && pwd)
python3 -B "$script/audit.py"
python3 -B "$script/notices.py" audit
python3 -B "$script/run_owner.py" audit
export RUN_ABI="$out/run_observed.rs"
python3 -B "$script/directories.py" audit
export PAGES_ABI="$out/pages_observed.rs" USERS_ABI="$out/users_observed.rs"
export NOTIFICATIONS_ABI="$out/noticed.rs"
export FRAME_CALLS="$out/calls"
mkdir "$FRAME_CALLS"
export FRAME_ABI="$out/observed.rs" CARGO_ENCODED_RUSTFLAGS="-Lnative=$out"
export CARGO_TARGET_DIR="$out/adapter-target" CARGO_PROFILE_DEV_DEBUG=0 RUST_TEST_THREADS=2
python3 -B "$script/overlay.py"
cd integrated/game
for pkg in core drift; do
    cargo test --offline --locked -p "exact-game-$pkg" > "$out/$pkg.log" 2>&1 || {
        tail -60 "$out/$pkg.log"
        exit 1
    }
    grep '^test result:' "$out/$pkg.log"
done
