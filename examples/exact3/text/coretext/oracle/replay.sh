#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
source oracle/env.sh
tmp=$(mktemp -d "$TMPDIR/replay.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
cat vendor/base/text.lsrk *.lsrk oracle/replay.lsrk >"$tmp/replay.lsrk"
python3 oracle/embed.py oracle/utf.bin.gz >>"$tmp/replay.lsrk"
cd "$tmp"
"$LASER" test replay.lsrk --json
