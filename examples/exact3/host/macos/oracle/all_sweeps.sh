#!/usr/bin/env bash
# Regenerate the exploratory mutation tables separately from the regular
# check. kmutate exits nonzero even on equivalent changes. Keep each row.
set -u
source oracle/sdk.sh
export TMPDIR="$TMPDIR/sweeps"
mkdir -p "$TMPDIR"
result=0
if [[ $# == 0 ]]; then set -- *.lsrk shared/release.lsrk; fi
for path in "$@"; do
    name=${path%.lsrk}
    full='./check.sh replay'
    case "$name" in
        shared/release) name=release; runner='python3 -B oracle/shared_check.py fast'; full='./check.sh shared'; max=40 ;;
        artifact) runner='python3 -B oracle/focused.py artifact'; max=16 ;;
        links|links_optional|links_desktop|captured|weights) runner='python3 -B oracle/link_sweep.py'; max=40 ;;
        config|bytes|calls|launch|native_views|reader|updates) runner="python3 -B oracle/sweep.py $name"; max=40 ;;
        documents|publish|plist|prebuilt|validate) runner="python3 -B oracle/focused.py $name"; max=40 ;;
        *) runner="python3 -B oracle/focused.py $name"; max=8 ;;
    esac
    if ! kmutate "$path" --timeout 3600 --max "$max" --root . --jobs 2 --fast "$runner" --run "$full" --out "$TMPDIR/$name.tsv"; then
        result=1
    fi
    if [[ "$name" == prebuilt ]]; then
        python3 -B oracle/pack_guards.py "$TMPDIR/$name.tsv" || exit 1
    fi
done
exit "$result"
