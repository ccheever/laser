#!/usr/bin/env bash
set -eu
export S=$(mktemp -d "$CARGO_TARGET_DIR/gbmut.XXXXXXXX")
trap 'rm -rf "$S"' EXIT
python3 oracle/replay.py
"$LASER" test "$S/replay.lsrk" --json >"$S/result"
