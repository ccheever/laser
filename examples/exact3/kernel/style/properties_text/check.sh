#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B properties_text/oracle/run.py --joined
fi
export KS_GROUP=properties_text
exec ./check.sh "$@"
