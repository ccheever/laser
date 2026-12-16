#!/usr/bin/env bash
# Run from the group. Only generated mutants and logs go into the build tree.
set -eu
export WC_SHARED_TYPES="$(cd .. && pwd)/types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR/lower_content/sample"
mkdir -p "$TMPDIR"
if [ "$#" -eq 0 ]; then set -- *.lsrk; fi
result=0
for path in "$@"; do
    stem=${path%.lsrk}
    case "$stem" in
        contrast|text_styles|svg) limit=10 ;;
        states|sound_walk) limit=5 ;;
        *) limit=1 ;;
    esac
    kmutate "$path" --root . --seed 813 --max "$limit" --jobs 1 \
        --out "$TMPDIR/$stem.tsv" --run "python3 -B oracle/mutant.py $stem" || result=1
done
exit "$result"
