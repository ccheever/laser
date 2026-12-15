#!/bin/bash
set -eu
mapfile -t prelude < deps
mapfile -t parts < join
cat "${prelude[@]/#/../}" "${parts[@]}" > "$TMPDIR/quick.lsrk"
"$LASER" check "$TMPDIR/quick.lsrk"
