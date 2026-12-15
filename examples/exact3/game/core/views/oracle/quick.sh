#!/bin/bash
set -eu
parts=()
while IFS= read -r part; do parts+=("$part"); done < join
{ source oracle/prelude.sh; cat "${parts[@]}"; } > "$TMPDIR/quick.lsrk"
"$LASER" check "$TMPDIR/quick.lsrk"
