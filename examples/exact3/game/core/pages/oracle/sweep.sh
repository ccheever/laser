#!/usr/bin/env bash
# Run from pages. Each child joins the mutated copy with its read-only prelude.
set -euo pipefail
export PAGES_DATA="$(realpath ../vendor/game/data)"
dest=${1:?directory for the TSV reports}
shift
mkdir -p "$dest"
status=0
for section in "$@"; do
    export PAGES_PROJECTION=0 PAGES_CELLS=0 PAGES_KEYS=0
    if [[ $section == cells ]]; then export PAGES_CELLS=1; fi
    if [[ $section == keycells ]]; then export PAGES_KEYS=1; fi
    file="$section.lsrk"
    if [[ $section == store ]]; then
        export PAGES_PROJECTION=1
        file="oracle/store.lsrk"
    fi
    kmutate "$file" --root . --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/faults.py' --out "$dest/$section.tsv" || status=1
done
exit "$status"
