#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
cmp ../checks/environment.sh vendor/environment.sh
source vendor/environment.sh
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export TMPDIR="$CARGO_TARGET_DIR/session-web/tmp"
mkdir -p "$TMPDIR"
case "${1:-}" in
    audit) python3 -B oracle/audit.py ;;
    ""|bench|k-only|trace|harvest) python3 -B oracle/check.py "$@" ;;
    *) echo "usage: ./check.sh [bench|k-only|trace|harvest|audit]" >&2; exit 2 ;;
esac
