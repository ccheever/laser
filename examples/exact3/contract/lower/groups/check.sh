#!/usr/bin/env bash
set -euo pipefail
case "${1:-}" in
  k|probe|mutate|regressions|bypass) ;;
  *) : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}" ;;
esac
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
  build=$(python3 -B -c 'import tempfile; print(tempfile.mkdtemp(prefix="lower-groups-"))')
  export CARGO_TARGET_DIR="$build"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_PROFILE_RELEASE_LTO=false
export RUST_TEST_THREADS="${RUST_TEST_THREADS:-2}"
export TMPDIR="$CARGO_TARGET_DIR/lower_groups"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
cd "$(dirname "$0")"
case "${1:-}" in
  mutate) shift; exec python3 -B oracle/mutate.py "$@" ;;
  live) exec python3 -B oracle/live.py ;;
  regressions) exec python3 -B oracle/regressions.py ;;
  bypass) exec python3 -B oracle/bypass.py ;;
  k|bench|harvest|slice|probe) exec python3 -B oracle/check.py "$@" ;;
  all) python3 -B oracle/check.py ;;
  refresh) exec python3 -B oracle/check.py refresh ;;
  "") python3 -B oracle/check.py ;;
  *) echo "Unknown check mode" >&2; exit 2 ;;
esac
python3 -B oracle/bypass.py record
python3 -B oracle/regressions.py
python3 -B oracle/live.py
if [[ "${1:-}" == all ]]; then python3 -B oracle/mutate.py; fi
python3 -B oracle/supplement.py
# The lead removes the receipt in its isolated stage before invoking us.
# Preserve an existing checkout receipt, including in a git archive.
if [[ ! -e evidence.json ]]; then cp "$TMPDIR/evidence.json" evidence.json; fi
echo "Evidence written to $TMPDIR/evidence.json"
