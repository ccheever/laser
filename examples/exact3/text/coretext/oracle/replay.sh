#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
source oracle/env.sh
tmp=$(mktemp -d "$TMPDIR/replay.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
{ bash oracle/join.sh; cat oracle/replay.lsrk oracle/face_cases.lsrk; python3 oracle/pressure.py; } >"$tmp/replay.lsrk"
python3 oracle/embed.py oracle/utf.bin.gz >>"$tmp/replay.lsrk"
if [[ ${1:-} == mutations ]]; then
    python3 oracle/mutations.py "$tmp/replay.lsrk" "$d/mutations.json" >"$tmp/mutants.lsrk"
    cat "$tmp/mutants.lsrk" >>"$tmp/replay.lsrk"
fi
cd "$tmp"
"$LASER" test replay.lsrk --json
