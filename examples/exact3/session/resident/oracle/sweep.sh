#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
export RESIDENT_SESSION="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/resident-tmp"
mkdir -p "$TMPDIR" mutations
export PYTHONDONTWRITEBYTECODE=1
if [ "$#" -eq 0 ]; then set -- $(cat sources.order); fi
work=$(mktemp -d "$TMPDIR/resident.XXXXXX")
trap 'rm -rf "$work"' EXIT
cp -R . "$work/"
status=0
for file in "$@"; do
    kmutate "$work/$file" --root "$work" --run 'if [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/fault.py' --out "mutations/${file%.lsrk}.tsv" || status=1
done
exit "$status"
