set -euo pipefail
export QUEUE_ABI="$TMPDIR/abi/queue.rs" CARGO_TARGET_DIR="$TMPDIR/contacts-target" CARGO_PROFILE_DEV_DEBUG=0
export RUSTFLAGS="-Lnative=$TMPDIR --cfg exact_game_two_contacts"
cd "$TMPDIR/adapter/game"
cargo test --jobs 1 --offline --locked -p exact-game-core --test suite held:: >"$TMPDIR/contacts.log" 2>&1 || {
    tail -65 "$TMPDIR/contacts.log"; exit 1
}
grep '^test result:' "$TMPDIR/contacts.log"
