#!/usr/bin/env bash
set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
s="$LANE_ROOT/scratch"
export TMPDIR="$s" PYTHONDONTWRITEBYTECODE=1 RUST_TEST_THREADS=2
ar rcs "$s/libengine_k.a" "$s/api.o"
python3 oracle/adapter/install.py
cd "$s/workspace"
diff -r "$LANE_ROOT/rust/engine/api/tests" engine/api/tests
for profile in default selected worker; do
    unset RUSTFLAGS
    package=exact-engine-api
    if [[ $profile == selected ]]; then
        export RUSTFLAGS='--cfg exact_native --cfg exact_typography --cfg exact_canvas_draw'
    elif [[ $profile == worker ]]; then
        package=exact-engine-worker
    fi
    cargo test --offline --locked -p "$package" > "$s/$profile.adapter" 2>&1 || {
        tail -65 "$s/$profile.adapter"
        exit 1
    }
    grep 'test result:' "$s/$profile.adapter"
done
