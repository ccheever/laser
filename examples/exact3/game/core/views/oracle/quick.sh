#!/bin/bash
set -eu
mapfile -t parts < join
{ source oracle/prelude.sh; cat "${parts[@]}"; } > "$TMPDIR/quick.lsrk"
"$LASER" check "$TMPDIR/quick.lsrk"
