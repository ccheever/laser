#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(python3 -B -c 'import tempfile; print(tempfile.mkdtemp(prefix="design-rows-"))')}"
export CARGO_TARGET_DIR="$(python3 -B -c 'from pathlib import Path; import os; print(Path(os.environ["CARGO_TARGET_DIR"]).resolve())')"
if [[ ${1:-} != k ]]; then
  export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?supply RUST_TREE or EXACT3_BASE}}"
  export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
fi
cd "$(dirname "${BASH_SOURCE[0]}")"
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_DEV_DEBUG=0
export PYTHONDONTWRITEBYTECODE=1
case "${1:-}" in
  joined) exec python3 -B oracle/combined.py ;;
  ""|k|bench|sweep|harvest) exec python3 -B oracle/check.py "$@" ;;
  *) echo 'usage: check.sh [k|bench|sweep|joined|harvest]' >&2; exit 2 ;;
esac
