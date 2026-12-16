#!/usr/bin/env bash
# Independent dependency probe. Run in a checkout containing engine/core-fetch.
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/shapes-repro"
mkdir -p "$TMPDIR"
(
    cd ../../engine/core-fetch
    python3 -B oracle/join.py
    echo
    cat ../../web/shapes/repro/fetch/authority.lsrk
) > "$TMPDIR/authority.lsrk"
"$LASER" test "$TMPDIR/authority.lsrk" --json --native-timeout-ms 3600000 | tee "$TMPDIR/authority.json" |
    python3 -B oracle/test_report.py "$TMPDIR/authority.lsrk"
