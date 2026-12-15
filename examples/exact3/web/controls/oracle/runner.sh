#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
if [[ "$(uname -s)" == Darwin ]]; then
    exec sandbox-exec -p '(version 1)(allow default)(deny network*)' "$@"
fi
exec python3 -B "$(dirname "$0")/../../oracle/offline.py" "$@"
