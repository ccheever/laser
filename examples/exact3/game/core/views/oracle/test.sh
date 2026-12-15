#!/bin/bash
set -eu
d=$(mktemp -d "$CARGO_TARGET_DIR/vtest.XXXXXXXX")
trap 'rm -rf "$d"' EXIT
mapfile -t parts < join
cat "${PRELUDE:-../types.lsrk}" "${parts[@]}" oracle/replay.lsrk > "$d/test.lsrk"
python3 oracle/replay.py oracle/vectors >> "$d/test.lsrk"
"$LASER" test "$d/test.lsrk"
