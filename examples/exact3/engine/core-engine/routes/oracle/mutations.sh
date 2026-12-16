#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/ce-routes"
mkdir -p "$TMPDIR"
export CE_ROUTES_ENGINE="$(cd .. && pwd)"
status=0
for name in "$@"; do
    fast="python3 -B oracle/mutate.py $name --fast"
    case "$name" in
        packet|reader|visits) cmd="python3 -B oracle/mutate.py $name" ;;
        spelling) cmd="$fast" ;;
        *) cmd='./check.sh mutant' ;;
    esac
    result=$(mktemp "$TMPDIR/sweep.XXXXXX")
    kmutate "$name.lsrk" --root . --max 40 --jobs 2 --fast "$fast" --run "$cmd" --out "$result" || status=1
    test -s "$result" || exit 1
    cp "$result" "oracle/$name.tsv"
    rm "$result"
    python3 -B oracle/verify_mutations.py "$name.lsrk"
done
exit "$status"
