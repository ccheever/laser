#!/bin/bash
set -euo pipefail
out=$1
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$out/scratch-target"
export GC_WRITE_LOG="$out/writes.txt" GC_SCRATCH_LOG="$out/writes-loans"
mkdir "$GC_SCRATCH_LOG"
cd "$out/scratch-source/game"
cargo test --offline --locked -p exact-game-core --test suite -- --exact --test-threads=1 \
    edges::a_resource_that_is_replaced_is_marked_before_its_old_value_is_dropped \
    edges::seeded_a_resource_dropped_before_it_is_marked_is_refused \
    paged::paged_resources_save_hash_restore_diff_and_do_not_warn \
    scratch::scratch_clears_once_and_survives_restore_load_and_separate_sims > "$out/writes.log" 2>&1 || {
        tail -25 "$out/writes.log"
        exit 1
    }
grep '^test result: ok. 4 passed' "$out/writes.log"
cd "$out"
./hash-seed --exact repeat_first_and_checkpoint_writes > writes-seed.log 2>&1 || {
    tail -25 writes-seed.log
    exit 1
}
grep '^test result: ok. 1 passed' writes-seed.log
test -s writes.txt
