#!/bin/bash
set -euo pipefail
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/mutation.XXXXXX")
echo "$TMPDIR"
failed=0
for file in "$@"; do
    export GP_FILE="$file"
    python3 oracle/mutation_record.py start "$file"
    kmutate "$file" --root . --max 40 --jobs 2 --seed 7 --timeout 3600 --out "$TMPDIR/$file.tsv" \
      --fast 'source "$LANE_ROOT/lane-env.sh"; bash oracle/fast.sh' \
      --run 'source "$LANE_ROOT/lane-env.sh"; bash oracle/fast.sh || exit 1
        if [ "$GP_FILE" != "blend.lsrk" ]; then
            W=$(mktemp -d "$TMPDIR/store.XXXXXX"); export W
            bash oracle/store.sh
        fi' || failed=1
    python3 oracle/mutation_record.py save "$file"
done
exit "$failed"
