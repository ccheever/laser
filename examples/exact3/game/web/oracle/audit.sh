#!/usr/bin/env bash
# Optional longer audit. Each run compares the affected K tests with the
# committed vectors in an isolated mutated source tree.
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/web_audit"
mkdir -p "$TMPDIR/oracle"
if [ "$#" = 0 ]; then set -- *.lsrk oracle/format.lsrk; fi
for f in "$@"; do
    if [ "$f" = rows.lsrk ]; then continue; fi
    echo "$f"
    : > "$TMPDIR/$f.tsv"
    cmd='if [ -n "${WEB_SHELL_INIT:-}" ]; then . "$WEB_SHELL_INIT"; fi;'
    kmutate "$f" --root . --out "$TMPDIR/$f.tsv" --jobs 2 --timeout 40 \
        --run "$cmd python3 -B oracle/fault.py '$f'" || echo "review $f"
    test -s "$TMPDIR/$f.tsv"
done
