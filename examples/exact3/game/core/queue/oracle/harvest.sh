set -euo pipefail
export QUEUE_LOG="$TMPDIR/observed" CARGO_TARGET_DIR="$TMPDIR/observer-target" CARGO_PROFILE_DEV_DEBUG=0
export RUSTFLAGS="--cfg exact_game_two_contacts"
python3 "$Q/oracle/tree.py" harvest
cd "$TMPDIR/harvest/game"
cargo test --offline --locked -p exact-game-core --lib --test suite -- \
    input_recording:: queued_tests:: held:: input_current:: queued:: --test-threads=1 >"$TMPDIR/observer.log" 2>&1 || {
    tail -50 "$TMPDIR/observer.log"; exit 1
}
cargo test --offline --locked -p exact-game-core --test development -- --test-threads=1 >>"$TMPDIR/observer.log" 2>&1 || {
    tail -50 "$TMPDIR/observer.log"; exit 1
}
grep '^test result:' "$TMPDIR/observer.log"
cd "$TMPDIR"
cut -d' ' -f2 observed | LC_ALL=C sort -u >admissions.txt
wc -l observed admissions.txt
cmp admissions.txt "$Q/oracle/admissions.txt"
