#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")/../.."
export TMPDIR="$CARGO_TARGET_DIR/captures-mutations"
mkdir -p "$TMPDIR"
status=0
for mod in "$@"; do
    kmutate "captures/$mod.lsrk" --root . --jobs 1 --max "${LC_SAMPLE:-4}" --seed 1186 \
      --run "if test -n \"\${LANE_ROOT:-}\"; then source \"\$LANE_ROOT/lane-env.sh\"; fi; PYTHONPATH=oracle python3 -B captures/oracle/run.py sweep $mod" \
      --out "$TMPDIR/$mod.tsv" || status=$?
done
exit "$status"
