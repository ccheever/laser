#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/sweep"
if [[ $# == 0 ]]; then
    set -- lib refusal bytes types reader names wmsg decode admit module traps num body exec interpreter errors rust selection metadata manifest main json_error wasm_abi wire
fi
for file in "$@"; do
    group=engine
    count=8
    case "$file" in
        lib) group=work; count=40 ;;
        wasm_abi|wire) group=guest; count=40 ;;
        refusal|bytes) group=refusal; count=40 ;;
        selection|rust|manifest|metadata|main|json_error) group=cli; count=6 ;;
    esac
    dest="$TMPDIR/sweep/$file.tsv"
    rm -f "$dest"
    status=0
    kmutate "$file.lsrk" --max "${MAX_FAULTS:-$count}" --jobs "${KM_JOBS:-1}" --timeout "${KM_TIMEOUT:-3600}" --root . --run "python3 oracle/mutate.py $group" --out "$dest" || status=$?
    [[ -s "$dest" && $status -le 1 ]]
    if [[ "$status" == 1 ]]; then grep -q $'\tSURVIVED\t' "$dest"; fi
    awk -F '\t' 'NR>1 && $6!="refused" {
        if ($6=="SURVIVED" && $1=="refusal.lsrk" && $4=="<" && $5=="<=" &&
            ($8=="if size<0: return 0xffffffff" || $8=="if n>dst.len or dst.len-n<2: return 0xffffffff")) next
        exit 1
    } END {if (NR<2) exit 1}' "$dest"
done
