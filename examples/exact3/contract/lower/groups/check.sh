#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
export RUST_TEST_THREADS="${RUST_TEST_THREADS:-2}"
export TMPDIR="$CARGO_TARGET_DIR/lower_groups"
mkdir -p "$TMPDIR"
cd "$(dirname "$0")"
case "${1:-}" in
  mutate) shift; exec python3 -B oracle/mutate.py "$@" ;;
  live) exec python3 -B oracle/live.py ;;
  regressions) exec python3 -B oracle/regressions.py ;;
  bypass) exec python3 -B oracle/bypass.py record ;;
  bench|harvest|slice|probe) exec python3 -B oracle/check.py "$@" ;;
  all) python3 -B oracle/check.py ;;
  refresh|"") python3 -B oracle/check.py "$@" ;;
  *) echo "Unknown check mode" >&2; exit 2 ;;
esac
python3 -B oracle/bypass.py record
python3 -B oracle/regressions.py
python3 -B oracle/live.py
if [[ "${1:-}" == all ]]; then python3 -B oracle/mutate.py; fi
python3 -B oracle/supplement.py
