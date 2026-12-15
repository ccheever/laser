#!/bin/bash
set -euo pipefail
cd "$POSE/.."
mapfile -t shared < base/join
mapfile -t world < world/join
cat "${shared[@]}" "${world[@]/#/world/}" > "$TMPDIR/world.lsrk"
cd "$POSE"
mapfile -t parts < join
cat "${parts[@]}" oracle/replay.lsrk oracle/world.lsrk >> "$TMPDIR/world.lsrk"
cd "$TMPDIR"
"$LASER" test world.lsrk --json | tee world.json
