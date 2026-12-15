#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d "$TMPDIR/expr_fault.XXXXXXXX")
python3 -B "$EX_ORACLE/replay.py"
{
    cat "$EX_ORACLE/prefix.lsrk"
    while read -r source; do cat "$source"; done <sources.txt
    cat oracle/replay.lsrk oracle/grammar.lsrk oracle/surface.lsrk cases.lsrk
} >"$tmp/replay.lsrk"
# Identical unchanged controls within this sweep share a result.
digest=$(python3 -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$tmp/replay.lsrk")
if [[ -f "$EX_ORACLE/$digest.pass" ]]; then exit 0; fi
"$LASER" test "$tmp/replay.lsrk" >"$tmp/output" 2>&1 || { tail -20 "$tmp/output"; exit 1; }
touch "$EX_ORACLE/$digest.pass"
