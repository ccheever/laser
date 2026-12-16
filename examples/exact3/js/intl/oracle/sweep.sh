#!/usr/bin/env bash
# Run from the crate directory. Compiler libraries live in the Laser checkout.
set -eu
export INTL_PILOT="$CARGO_TARGET_DIR/intl-pilot"
source oracle/pilot.sh
results="${INTL_RESULTS:-$CARGO_TARGET_DIR/intl-mutations}"
mkdir -p "$results"
if [ "$#" = 0 ]; then set -- *.lsrk vendor/*.lsrk vendor/base/*.lsrk; fi
rc=0
for file in "$@"; do
    extra=""
    case "$file" in
        vendor/*) extra=" --vendor" ;;
        compact.lsrk) extra=" --compact" ;;
    esac
    mkdir -p "$results/$(dirname "$file")"
    vectors="${INTL_ENV:-}python3 -B oracle/mutate.py$extra"
    if [ -n "${INTL_CORPUS:-}" ]; then
        # The committed provider cases need the staged crate and assets
        # that check.sh leaves; they run only on faults the vectors accept.
        kmutate "$file" --root . --jobs "${INTL_JOBS:-2}" --out "$results/${file%.lsrk}.tsv" \
            --fast "$vectors" --run "$vectors && bash oracle/corpus.sh" || rc=1
    else
        kmutate "$file" --root . --jobs "${INTL_JOBS:-2}" --out "$results/${file%.lsrk}.tsv" \
            --run "$vectors" || rc=1
    fi
done
exit "$rc"
