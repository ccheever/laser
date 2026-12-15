#!/usr/bin/env bash
set -euo pipefail
s="$EA_BUILD"
here="$PWD"
export TMPDIR="$s" PYTHONDONTWRITEBYTECODE=1 RUST_TEST_THREADS=2
python3 oracle/adapter/install.py
cd "$s/workspace"
diff -r "$RUST_TREE/engine/api/tests" engine/api/tests
diff -r "$RUST_TREE/engine/core-engine/src" engine/core-engine/src
diff -r "$RUST_TREE/engine/origin/src" engine/origin/src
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
    if [[ $profile != worker ]]; then
        grep '^native API guard matched ' "$s/$profile.adapter"
    fi
    grep 'test result:' "$s/$profile.adapter"
done
# These public calls must fail even outside probes.py, in cargo test itself.
for name in ea_lookup_segment ea_collection_kind; do
    if EA_SKIP_K="$name" cargo test --offline --locked -p exact-engine-api --test ea_runtime >"$s/$name.skip" 2>&1; then
        exit 1
    fi
    grep -F "bypassed $name" "$s/$name.skip"
    grep -F 'missing native viewport or collection call' "$s/$name.skip"
done
unset RUSTFLAGS
cargo run --offline --locked -p exact-collection-door --example ea_calls > "$s/door.adapter"
diff -u <(grep -E '^(collection|collection_id|reason|origin) ' "$s/answers") "$s/door.adapter"
grep '^batch ' "$s/answers" > "$s/batches"
export RUSTFLAGS='--cfg exact_native --cfg exact_typography --cfg exact_canvas_draw'
cargo run --offline --locked -p exact-engine-api --example ea_wire < "$s/batches" > "$s/wire.adapter"
diff -u <(grep -E '^(image_read|draw_wire) ' "$s/answers") "$s/wire.adapter"
cargo build --offline --locked -p exact-engine-api --example ea_probe --example ea_extra
# Some deliberately bypassed wrappers panic in the caller.
ulimit -c 0
python3 "$here/oracle/adapter/probes.py" | tee "$s/trace.log"
