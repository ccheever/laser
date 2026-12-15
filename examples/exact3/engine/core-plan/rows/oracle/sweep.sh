#!/usr/bin/env bash
set -eu
dest="${CARGO_TARGET_DIR}/cp_rows/sweep"
mkdir -p "$dest"
for name in "$@"; do
    kmutate "$name.lsrk" --max "${LIMIT:-40}" --root . --out "$dest/$name.tsv" --run "if test -n \"\${LANE_ROOT:-}\"; then . \"\$LANE_ROOT/lane-env.sh\"; fi; python3 -B oracle/mutant.py $name" >"$dest/$name.log" 2>&1 || tail -n 10 "$dest/$name.log"
done
