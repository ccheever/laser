#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
base="$CARGO_TARGET_DIR/shape-audit"
mkdir -p "$base/src/oracle"
rm -f "$base/src/"*.lsrk
export TMPDIR="$base"
cp *.lsrk ../types.lsrk ../shared/plan_view.lsrk ../vendor/base/006/*.lsrk "$base/src/"
cp oracle/{samples.py,fast.py,mutate.py,private.lsrk,wasm.mjs,vectors.tsv,refusals.tsv} "$base/src/oracle/"
status=0
for src in "$@"; do
    kmutate "$base/src/$src" --root "$base/src" --seed 41 --max 40 --jobs 2 --timeout 180 \
        --out "$base/$src.tsv" --fast 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/fast.py '"$src" \
        --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/fast.py full' || { echo "Inspect $src"; status=1; }
done
exit "$status"
