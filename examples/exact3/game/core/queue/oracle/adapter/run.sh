set -euo pipefail
if [[ -x "$HOME/.bun-1.4.5/bin/bun" ]]; then export PATH="$HOME/.bun-1.4.5/bin:$PATH"; fi
export QUEUE_ABI="$TMPDIR/abi/queue.rs" CARGO_TARGET_DIR="$TMPDIR/adapt-target" CARGO_PROFILE_DEV_DEBUG=0
export RUSTFLAGS="-Lnative=$TMPDIR"
if [[ ! -d $TMPDIR/adapter ]]; then python3 "$Q/oracle/tree.py" adapter; fi
cd "$TMPDIR/adapter/game"
run_test() {
    local file=$1
    shift
    cargo test --jobs 1 --offline --locked "$@" >"$TMPDIR/$file.log" 2>&1 || {
        tail -65 "$TMPDIR/$file.log"; exit 1
    }
    grep '^test result:' "$TMPDIR/$file.log"
}
run_test core -p exact-game-core
run_test replay -p exact-game-replay
