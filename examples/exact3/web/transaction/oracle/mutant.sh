#!/usr/bin/env bash
set -euo pipefail
# Each kmutate worker gets its own archive, bindings and executable.
export TMPDIR="$(mktemp -d "${CARGO_TARGET_DIR:?}/tx-probe.XXXXXXXX")"
trap 'rm -rf -- "$TMPDIR"' EXIT
python3 -B oracle/check.py probe "$@"
