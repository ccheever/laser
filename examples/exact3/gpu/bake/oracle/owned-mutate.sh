#!/usr/bin/env bash
set -eu
export S=$(mktemp -d "$CARGO_TARGET_DIR/gbmut.XXXXXXXX")
trap 'rm -rf "$S"' EXIT
python3 oracle/owned_cases.py "$1"
"$LASER" test "$S/unit.lsrk" --native-timeout-ms 20000 --json >"$S/result" || { head -c 500 "$S/result"; exit 1; }
