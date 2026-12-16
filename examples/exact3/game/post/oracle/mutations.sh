#!/bin/bash
set -uo pipefail
failed=0
# Repeat from the crate root. Use the same vector and private suite on each edit.
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/mutation.XXXXXX")
echo "$TMPDIR"
python3 oracle/mutation_record.py start || exit 1
for file in ${GP_FILES:-$(cat modules) owner.lsrk types.lsrk stage.lsrk}; do
    export GP_FILE=$file
    kmutate "$file" --root . --max "${GP_MUTANTS:-1}" --seed 7 --timeout 3600 --out "$TMPDIR/$file.tsv" --run '
        if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi
        bash oracle/mutant.sh
    ' || failed=1
done
if [[ -z ${GP_FILES:-} && $failed == 0 ]]; then
    python3 oracle/mutation_record.py save || exit 1
fi
exit $failed
