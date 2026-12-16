#!/usr/bin/env bash
# Run from the group. Only generated mutants and logs go into the build tree.
set -eu
export WC_SHARED_TYPES="$(cd .. && pwd)/types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR/lower_content/sample"
mkdir -p "$TMPDIR"
WC_PILOT=$(python3 -B oracle/build_pilot.py)
export WC_PILOT
if [ "$#" -eq 0 ]; then set -- *.lsrk; fi
result=0
for path in "$@"; do
    stem=${path%.lsrk}
    case "$stem" in
        sound_walk|count_walk) limit=24 ;;
        names|parts|miswiring) limit=8 ;;
        contrast|text_styles|svg) limit=10 ;;
        states) limit=5 ;;
        *) limit=1 ;;
    esac
    command="python3 -B oracle/mutant.py $stem"
    if [ -n "${WC_SHELL_ENV:-}" ]; then command=". '$WC_SHELL_ENV' && $command"; fi
    kmutate "$path" --root . --seed 813 --max "$limit" --jobs 2 \
        --out "$TMPDIR/$stem.tsv" --fast "$command --fast" --run "$command" || result=1
done
exit "$result"
