#!/usr/bin/env bash
if [[ -n "$LANE_ROOT" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/webprojection"
src=$1
dest="$TMPDIR/mutation-${src%.lsrk}"
mkdir -p "$dest"
cp *.lsrk "$dest"
cp vendor/base/*/text.lsrk ../types.lsrk "$dest"
sed -n '/^pub fn test_web_projection_0()/,$p' "$TMPDIR/replay.lsrk" > "$dest/tests.k"
printf 'cat' > "$dest/assemble"
for file in *.lsrk; do printf ' %s' "$file" >> "$dest/assemble"; done
printf ' tests.k > trial.lsrk\n"$LASER" test trial.lsrk --json\n' >> "$dest/assemble"
cd "$dest"
kmutate "$src" --root . --max "${2:-40}" --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; . ./assemble' --out "$TMPDIR/$src.tsv"
