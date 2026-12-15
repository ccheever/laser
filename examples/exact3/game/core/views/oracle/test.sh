#!/bin/bash
set -eu
d=$(mktemp -d "$CARGO_TARGET_DIR/vtest.XXXXXXXX")
trap 'rm -rf "$d"' EXIT
mapfile -t parts < join
if [[ -z ${PRELUDE:-} ]]; then mapfile -t prelude < deps; cat "${prelude[@]/#/../}" > "$d/prelude.lsrk"; PRELUDE="$d/prelude.lsrk"; fi
cat "$PRELUDE" "${parts[@]}" oracle/replay.lsrk > "$d/test.lsrk"
if [[ -f oracle/rig.lsrk ]]; then cat oracle/rig.lsrk >> "$d/test.lsrk"; fi
if [[ -f oracle/overlay.lsrk ]]; then cat oracle/overlay.lsrk >> "$d/test.lsrk"; fi
if [[ -f oracle/private.lsrk ]]; then cat oracle/private.lsrk >> "$d/test.lsrk"; fi
python3 oracle/replay.py oracle/vectors >> "$d/test.lsrk"
"$LASER" test "$d/test.lsrk"
