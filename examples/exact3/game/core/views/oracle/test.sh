#!/bin/bash
set -eu
d=$(mktemp -d "$CARGO_TARGET_DIR/vtest.XXXXXXXX")
trap 'rm -rf "$d"' EXIT
parts=()
while IFS= read -r part; do parts+=("$part"); done < join
if [[ -z ${PRELUDE:-} ]]; then source oracle/prelude.sh > "$d/prelude.lsrk"; PRELUDE="$d/prelude.lsrk"; fi
cat "$PRELUDE" "${parts[@]}" oracle/replay.lsrk > "$d/test.lsrk"
if [[ -f oracle/rig.lsrk ]]; then cat oracle/rig.lsrk >> "$d/test.lsrk"; fi
if [[ -f oracle/overlay.lsrk ]]; then cat oracle/overlay.lsrk >> "$d/test.lsrk"; fi
if [[ -f oracle/private.lsrk ]]; then cat oracle/private.lsrk >> "$d/test.lsrk"; fi
if [[ -f oracle/batches.lsrk ]]; then cat oracle/batches.lsrk >> "$d/test.lsrk"; fi
python3 oracle/replay.py oracle/vectors >> "$d/test.lsrk"
"$LASER" test "$d/test.lsrk"
