#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$out/scratch-target"
export GC_RESTORE_LOG="$out/restore.txt" GC_SCRATCH_LOG="$out/restore-loans"
mkdir "$GC_SCRATCH_LOG"
cd "$out/scratch-source/game"
cargo test --offline --locked -p exact-game-core --test suite --test content -- --exact --test-threads=1 \
    scratch::scratch_clears_once_and_survives_restore_load_and_separate_sims \
    paged::paged_resources_save_hash_restore_diff_and_do_not_warn \
    content_initialisers::restore_and_open_preserve_both_content_and_pending_edits \
    content_initialisers::seeded_skip_restore_is_refused \
    checkpoints_forks_and_restores_share_the_sealed_content > "$out/restore.log" 2>&1 || {
        tail -30 "$out/restore.log"
        exit 1
    }
grep '^test result:' "$out/restore.log"
test -s "$out/restore.txt"
cd "$out"
GC_RESTORE_LOG="$out/restore-seed.txt" ./hash-seed --exact restore_empty_unchanged_and_replaced > restore-seed.log 2>&1 || {
    tail -25 restore-seed.log
    exit 1
}
grep '^test result:' restore-seed.log
test -s restore-seed.txt
