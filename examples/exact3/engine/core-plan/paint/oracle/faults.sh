#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export PAINT_SNAPSHOTS="$(realpath ../../../base/snapshot)"
export PAINT_TYPES="$(realpath ../types.lsrk)"
export TMPDIR="$CARGO_TARGET_DIR"
snapshot="$(mktemp -d "$TMPDIR/paint_faults_XXXXXXXX")"
cp -r . "$snapshot/"
status=0
for f in "$@"; do
    (cd "$snapshot"; export PAINT_FOCUS="$f"; kmutate "$f.lsrk" --root . --run './check.sh replay' --max "${MUTATIONS:-10}" --out "oracle/mutations/$f.tsv") || status=1
    cp "$snapshot/oracle/mutations/$f.tsv" oracle/mutations/
done
exit "$status"
