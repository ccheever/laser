#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B gradients/oracle/run.py --joined
fi
export KS_GROUP=gradients
exec ./check.sh "$@"
