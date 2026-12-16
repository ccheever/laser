#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export TMPDIR="${CARGO_TARGET_DIR:?}/captures-mutations"
mkdir -p "$TMPDIR"
status=0
for mod in "$@"; do
    kmutate "captures/$mod.lsrk" --root . --jobs 2 --max 4 --seed 1186 \
      --fast "LC_GATE_SLOT=fast-\$\$ ./captures/check.sh sweep $mod" \
      --run 'LC_GATE_SLOT=full-$$ ./captures/check.sh sweep all' \
      --out "$TMPDIR/$mod.tsv" || status=$?
done
exit "$status"
