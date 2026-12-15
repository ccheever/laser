#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B roles/oracle/run.py --joined
fi
export KS_GROUP=roles
exec ./check.sh "$@"
