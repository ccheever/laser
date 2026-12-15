#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$out/scratch-target"
export GC_HASH_LOG="$out/hash.txt"
export GC_SCRATCH_LOG="$out/hash-loans"
mkdir "$GC_SCRATCH_LOG"
cd "$out/scratch-source/game"
cargo test --offline --locked -p exact-game-core --test suite --test content -- --exact --test-threads=1 \
    scratch::scratch_clears_once_and_survives_restore_load_and_separate_sims \
    paged::paged_resources_save_hash_restore_diff_and_do_not_warn \
    a_ticks_hash_work_does_not_grow_with_content_size \
    seeded_rehash_of_content_is_refused > "$out/hash.log" 2>&1 || {
        tail -30 "$out/hash.log"
        exit 1
    }
grep '^test result:' "$out/hash.log"
test -s "$out/hash.txt"
