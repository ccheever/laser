#!/usr/bin/env bash
# Regenerate the exploratory mutation tables separately from the regular
# check. kmutate exits nonzero even on equivalent changes. Keep each row.
set -u
source oracle/sdk.sh
export TMPDIR="$TMPDIR/sweeps"
mkdir -p "$TMPDIR"
result=0
for path in *.lsrk; do
    name=${path%.lsrk}
    case "$name" in
        links|links_optional|links_desktop|captured|weights) runner='python3 -B oracle/link_sweep.py'; max=40 ;;
        bytes|calls|launch|native_views|reader|updates) runner="python3 -B oracle/sweep.py $name"; max=40 ;;
        documents|publish|plist|validate) runner="python3 -B oracle/focused.py $name"; max=40 ;;
        config) runner='./check.sh replay'; max=40 ;;
        *) runner="python3 -B oracle/focused.py $name"; max=8 ;;
    esac
    if ! kmutate "$path" --timeout 65 --max "$max" --root . --run "$runner" --out "$TMPDIR/$name.tsv"; then
        result=1
    fi
done
exit "$result"
