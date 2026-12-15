#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/websplit"
cat "$TMPDIR/websplit.lsrk" repro/data_{arms,library,split}.lsrk repro/delivery_cold_scroll.lsrk > "$TMPDIR/provider_limits.lsrk"
"$LASER" test "$TMPDIR/provider_limits.lsrk" --json
# Independent diagnostic for the loan. Print the actual result even on a
# compiler that has added support since this experiment.
"$LASER" check repro/word_loan.lsrk
