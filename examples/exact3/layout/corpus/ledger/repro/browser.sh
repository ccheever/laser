#!/usr/bin/env bash
# Reuse the connected Rust test binary and its matching scratch data.
set -eo pipefail
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
base="$CARGO_TARGET_DIR/layout-corpus${LC_GATE_SLOT:+-slot-${LC_GATE_SLOT}}-ledger"
binary=$(sed -n 's/.*Running unittests src\/main.rs (\(.*\))/\1/p' "$base/adapter-corpus.log" | head -1)
if [[ ! -x "$binary" ]]; then
    echo 'Run ./check.sh integration first in the same slot.' >&2
    exit 1
fi
cd "$base/ledger_integration/layout/corpus"
exec "$binary" --ignored --exact reduce::tests::browser_reducer_reaches_a_smaller_document_with_real_geometry
