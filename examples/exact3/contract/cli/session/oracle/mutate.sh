#!/usr/bin/env bash
set -eu
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/session-mutations-${1:?}"
staged="$TMPDIR/input"
mkdir -p "$staged/oracle"
cp ./*.lsrk order ../paths/root.lsrk ../shared.lsrk vendor/base/*.lsrk "$staged/"
cp oracle/*.lsrk oracle/replay.sh oracle/wasm.js oracle/wasm.py "$staged/oracle/"
cd "$staged"
for name in "$@"; do
    kmutate "$name.lsrk" --root . --max "${MUTATIONS:-40}" --run "bash oracle/replay.sh" --out "$TMPDIR/$name.tsv" || test -s "$TMPDIR/$name.tsv"
done
