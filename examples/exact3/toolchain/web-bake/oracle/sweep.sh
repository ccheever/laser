#!/usr/bin/env bash
# kmutate sample of K files. Each result goes to $TMPDIR/sweep/FILE.tsv
# with FILE.json beside it: the compiler pin and the hash of every input
# the mutation command reads (oracle/sweep_hash.py). Copy both into
# oracle/sweeps to record them; check.sh then reports each recorded sweep
# as current or stale instead of running it again. At most 40 faults and
# two jobs a file (WORKAROUNDS, "Mutation sweeps cost half of the fleet's
# CPU"). A survivor is listed; it needs a vector or test, or a line in
# mutation-survivors.tsv.
set -euo pipefail
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/sweep"
if [[ $# == 0 ]]; then
    set -- lib refusal bytes types reader names wmsg decode admit module traps num body exec interpreter errors rust selection metadata manifest main json_error wasm_abi wire
fi
jobs=${KM_JOBS:-1}
(( jobs > 2 )) && jobs=2
failed=0
for file in "$@"; do
    group=engine
    count=8
    case "$file" in
        lib) group=work; count=40 ;;
        wasm_abi|wire) group=guest; count=40 ;;
        refusal|bytes) group=refusal; count=40 ;;
        selection|rust|manifest|metadata|main|json_error) group=cli; count=6 ;;
    esac
    count=${MAX_FAULTS:-$count}
    (( count > 40 )) && count=40
    dest="$TMPDIR/sweep/$file.tsv"
    rm -f "$dest" "${dest%.tsv}.json"
    python3 oracle/sweep_hash.py "$file" "$group" > "${dest%.tsv}.json"
    status=0
    # The command ends at its first failing stage (oracle/mutate.py).
    kmutate "$file.lsrk" --max "$count" --jobs "$jobs" --timeout "${KM_TIMEOUT:-3600}" --root . \
        --run "python3 oracle/mutate.py $group" --out "$dest" || status=$?
    if [[ ! -s "$dest" || $status -gt 1 ]]; then
        echo "sweep of $file did not complete (kmutate exit $status)" >&2
        rm -f "${dest%.tsv}.json"
        failed=1
        continue
    fi
    awk -F '\t' -v f="$file" 'NR>1 {n++; if ($6=="refused") r++; else if ($6=="SURVIVED") {s++; print "survivor " $1 ":" $2 " " $4 " -> " $5}}
        END {printf "%s: %d seeded, %d refused, %d survived\n", f, n, r, s}' "$dest"
done
exit "$failed"
