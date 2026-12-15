#!/bin/bash
set -euo pipefail
out=$1
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$out/scratch-target"
export GC_DIRECTORY_LOG="$out/directory.txt" GC_SCRATCH_LOG="$out/directory-loans"
mkdir "$GC_SCRATCH_LOG"
cd "$out/scratch-source/game"
cargo test --offline --locked -p exact-game-core --test suite -- --exact --test-threads=1 \
    paged::paged_resources_save_hash_restore_diff_and_do_not_warn \
    scratch::scratch_clears_once_and_survives_restore_load_and_separate_sims > "$out/directory.log" 2>&1 || {
        tail -25 "$out/directory.log"
        exit 1
    }
grep '^test result: ok. 2 passed' "$out/directory.log"
# Keep cross-binary order fixed even when Cargo changes target ordering.
cargo test --offline --locked -p exact-game-core --test content -- --exact --test-threads=1 \
    checkpoints_forks_and_restores_share_the_sealed_content \
    content_is_set_once_and_is_immutable > "$out/directory-content.log" 2>&1 || {
        tail -25 "$out/directory-content.log"
        exit 1
    }
grep '^test result: ok. 2 passed' "$out/directory-content.log"
cd "$out"
./hash-seed --exact repeat_first_and_checkpoint_writes > directory-seed.log 2>&1 || {
    tail -25 directory-seed.log
    exit 1
}
grep '^test result: ok. 1 passed' directory-seed.log
test -s directory.txt
