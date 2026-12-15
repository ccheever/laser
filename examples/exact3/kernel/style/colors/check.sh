#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B colors/oracle/run.py --joined
fi
export KS_GROUP=colors
exec ./check.sh "$@"
