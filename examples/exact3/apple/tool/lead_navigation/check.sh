#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export AT_WORK="${AT_WORK:-${CARGO_TARGET_DIR:?}/lead_navigation}"
if [[ ${1:-} == integrate || ${1:-} == libraries ]]; then exec ./run.sh "$@"; fi
mkdir -p "$AT_WORK"
python3 -B oracle/stage_lead.py "$@"
