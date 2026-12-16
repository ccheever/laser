#!/usr/bin/env bash
if [[ -n "$LANE_ROOT" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/webprojection"
src=$1
dest=$(mktemp -d "$TMPDIR/fault.XXXXXXXX")
mkdir -p "$dest/dep"
cp *.lsrk "$dest"
cp "$TMPDIR"/*.lsrk "$dest/dep"
sed -n '/^pub fn test_web_projection_0()/,$p' "$TMPDIR/replay.lsrk" > "$dest/tests.k"
cat > "$dest/assemble" <<'SCRIPT'
set -e
grep -h '^from ' ./*.lsrk > dep/trial.lsrk
grep -hv '^from ' ./*.lsrk >> dep/trial.lsrk
cat tests.k >> dep/trial.lsrk
"$LASER" test dep/trial.lsrk --native-timeout-ms 3600000 --json
SCRIPT
cd "$dest"
kmutate "$src" --root . --timeout 1500 --max "${2:-40}" --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; . ./assemble' --out "$TMPDIR/$src.tsv"
