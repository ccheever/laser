#!/bin/bash
set -uo pipefail
failed=0
# Repeat from the crate root. Use the same vector and private suite on each edit.
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/mutation.XXXXXX")
for file in ${GP_FILES:-$(cat modules) owner.lsrk types.lsrk stage.lsrk}; do
    export GP_FILE=$file
    kmutate "$file" --root . --max "${GP_MUTANTS:-1}" --seed 7 --timeout 3600 --out "$TMPDIR/$file.tsv" --run '
        if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi
        bash oracle/mutant.sh
    ' || failed=1
done
exit $failed
