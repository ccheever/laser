#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
export PW_REPLAY="${PW_REPLAY:-$TMPDIR/pw/replay.lsrk}"
for f in "$@"; do
    export PW_ORIGINAL="$PWD/$f"
    kmutate "$f" --root . --out "$TMPDIR/pw/$f.tsv" --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/mutate.py' || status=1
done
exit ${status:-0}
