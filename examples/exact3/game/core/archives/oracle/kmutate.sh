#!/bin/bash
# oracle/kmutate.sh RESULTS FILE.lsrk...: the exhaustive kmutate run, once
# per implementation file, with the sweep command (every three-arm test,
# the Rust-labelled corpus and the recorded writes, natively). Needs LASER,
# CARGO_TARGET_DIR and kmutate on PATH; RUST_TREE is not used.
set -uo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")/.."
res=$(mkdir -p "$1" && cd "$1" && pwd); shift
mkdir -p "$CARGO_TARGET_DIR"
out=$(mktemp -d "$CARGO_TARGET_DIR/kmutate.XXXXXXXX")
(
    cd ..
    while read -r part; do cat "$part"; done < base/join
    while read -r part; do cat "$part"; done < base/data.join
    cat saves/head.lsrk
) > "$out/base"
export AR_BASE="$out/base" TMPDIR="$out" ARCHIVE_SWEEP=1
for f in "$@"; do
    export FILE="$f"
    kmutate "$f" --root . --run 'bash oracle/mutant.sh "$AR_BASE"' --max "${MUTATIONS:-100000}" --jobs "${JOBS:-3}" --timeout 40 --out "$res/$f.tsv" > "$res/$f.log" 2>&1
    head -2 "$res/$f.log"
done
