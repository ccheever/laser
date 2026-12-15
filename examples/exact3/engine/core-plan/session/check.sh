#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ ${1-} == bench ]]; then exec python3 -B oracle/bench.py; fi
exec python3 -B oracle/check.py "$@"
