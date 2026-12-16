#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/packages-mutations"
mkdir -p "$TMPDIR"
export AT_PACKAGE_ROOT="$(cd .. && pwd)"
limit=${LIMIT:-5}
jobs=${SWEEP_JOBS:-1}
((limit > 0 && limit <= 40 && jobs > 0 && jobs <= 2))
status=0
for file in "$@"; do
    export AT_SWEEP_FILE="$file"
    kmutate "$file.lsrk" --root . --max "$limit" --jobs "$jobs" --timeout "${SWEEP_TIMEOUT:-600}" --seed 1024 \
        --out "$TMPDIR/$file.tsv" \
        --fast 'if [ -n "${AT_SHELL_ENV:-}" ]; then . "$AT_SHELL_ENV"; fi
                CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./check.sh fast' \
        --run 'if [ -n "${AT_SHELL_ENV:-}" ]; then . "$AT_SHELL_ENV"; fi
               CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./check.sh replay' >"$TMPDIR/$file.log" 2>&1 || status=1
    cat "$TMPDIR/$file.log"
done
exit "$status"
