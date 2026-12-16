#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/web_audit"
mkdir -p "$TMPDIR/oracle"
if [ "$#" = 0 ]; then set -- *.lsrk oracle/format.lsrk; fi
for f in "$@"; do
    if [ "$f" = rows.lsrk ]; then continue; fi
    echo "$f"
    cmd='if [ -n "${WEB_SHELL_INIT:-}" ]; then . "$WEB_SHELL_INIT"; fi;'
    python3 -B oracle/fingerprint.py "$f" > "$TMPDIR/$f.inputs"
    : > "$TMPDIR/$f.tsv"
    kmutate "$f" --root . --out "$TMPDIR/$f.tsv" --jobs 2 --max 40 --timeout 90 \
        --fast "$cmd WEB_AUDIT_NATIVE=1 python3 -B oracle/fault.py '$f'" \
        --run "$cmd WEB_AUDIT_NATIVE=0 python3 -B oracle/fault.py '$f'" || echo "review $f"
    test -s "$TMPDIR/$f.tsv"
    python3 -B oracle/fingerprint.py "$f" | cmp - "$TMPDIR/$f.inputs"
done
