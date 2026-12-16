#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/web_events" EVENT_ROOT="$PWD"
mkdir -p "$TMPDIR" oracle/kmutate
stage="$(mktemp -d "$TMPDIR/audit.XXXXXXXX")"
export EVENT_TESTS="$stage/tests"
./check.sh prepare
mkdir "$stage/k"
cp ./*.lsrk "$stage/k/"
if [[ $# == 0 ]]; then set -- *.lsrk; fi
audit_event_file() {
    local file="$1"
    export EVENT_FILE="$file"
    kmutate "$stage/k/$file" --root "$stage/k" --run 'python3 -B "$EVENT_ROOT/oracle/mutate.py"' --out "$stage/$file.tsv" || echo "review $file"
    test -s "$stage/$file.tsv"
    cp "$stage/$file.tsv" "oracle/kmutate/$file.tsv"
}
# The two workers read the same immutable input. kmutate makes a private
# copy per fault. Leave two slots for the linked Cargo tests.
if [[ "${EVENT_MUTATION_JOBS:-2}" == 1 ]]; then
    for file in "$@"; do audit_event_file "$file"; done
    exit 0
fi
while (( $# >= 2 )); do
    audit_event_file "$1" &
    first=$!
    audit_event_file "$2"
    wait "$first"
    shift 2
done
if (( $# )); then audit_event_file "$1"; fi
