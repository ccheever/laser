#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export TMPDIR="${CARGO_TARGET_DIR:?}/typography"
mkdir -p "$TMPDIR"
if [[ ${1:-} == integration ]]; then exec python3 -B oracle/adapter/linked.py "${@:2}"; fi
if [[ ${1:-} == swift ]]; then exec python3 -B oracle/probes.py; fi
if [[ ${1:-} == sweep ]]; then exec python3 -B oracle/sweeps.py; fi
if [[ ${1:-} == device ]]; then exec python3 -B oracle/adapter/device.py; fi
if [[ ${1:-} == isolate ]]; then exec python3 -B oracle/adapter/isolate.py; fi
if [[ ${1:-} == join ]]; then exec python3 -B oracle/join.py; fi
exec python3 -B oracle/check.py "$@"
