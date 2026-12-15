#!/usr/bin/env bash
# Run from pages. Each child joins the mutated copy with its read-only prelude.
set -euo pipefail
export PAGES_DATA="$(realpath ../vendor/game/data)"
dest=${1:?directory for the TSV reports}
shift
mkdir -p "$dest"
status=0
for section in "$@"; do
    kmutate "$section.lsrk" --root . --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/faults.py' --out "$dest/$section.tsv" || status=1
done
exit "$status"
