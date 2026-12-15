#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR/web_images" "$LASER_CACHE_DIR"
export TMPDIR="$(cd "$CARGO_TARGET_DIR/web_images" && pwd -P)"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true RUST_TEST_THREADS=2
if [[ ${1:-} == control ]]; then exec python3 -B oracle/control.py; fi
if [[ ${1:-} == mutations ]]; then shift; . oracle/audit.sh "$@"; exit; fi
if [[ $# -eq 0 || $1 == vectors ]]; then
    python3 -B oracle/tree.py > "$TMPDIR/stock.log" 2>&1 || { tail -50 "$TMPDIR/stock.log"; exit 1; }
fi
if [[ $# -ne 0 ]]; then exec python3 -B oracle/check.py "$@"; fi
python3 -B oracle/check.py vectors
# The two Cargo jobs and one mutation compiler use separate scratch roots.
( python3 -B oracle/check.py seeds && ( . oracle/audit.sh ) ) &
faults=$!
result=0
python3 -B oracle/check.py full || result=$?
python3 -B oracle/check.py docs || result=$?
wait "$faults"
python3 -B oracle/check.py evidence
exit "$result"
