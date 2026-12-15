#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d "$TMPDIR/expr_fault.XXXXXXXX")
python3 -B "$EX_ORACLE/replay.py"
{
    cat "$EX_ORACLE/prefix.lsrk"
    while read -r source; do cat "$source"; done <sources.txt
    cat oracle/replay.lsrk oracle/grammar.lsrk cases.lsrk
} >"$tmp/replay.lsrk"
"$LASER" test "$tmp/replay.lsrk" >"$tmp/output" 2>&1 || { tail -20 "$tmp/output"; exit 1; }
