#!/usr/bin/env bash
set -eu
if [[ -n ${WV_SHELL_ENV:-} ]]; then source "$WV_SHELL_ENV"; fi
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/wv"
mkdir -p "$TMPDIR"
case "${1:-}" in
  survey) exec python3 -B oracle/survey.py ;;
  k|bench|'') exec python3 -B oracle/run.py "$@" ;;
  *) echo "Usage: ./check.sh [k|bench|survey]" >&2; exit 2 ;;
esac
