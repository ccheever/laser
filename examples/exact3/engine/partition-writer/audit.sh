#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
work="${PW_WORK:-$TMPDIR/pw}"
export PW_REPLAY="${PW_REPLAY:-$work/replay.lsrk}"
for f in "$@"; do
    export PW_ORIGINAL="$PWD/$f"
    kmutate "$f" --root . --out "$work/$f.tsv" --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/mutate.py' || status=1
done
exit ${status:-0}
