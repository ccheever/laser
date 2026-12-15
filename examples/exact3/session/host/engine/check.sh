#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ ${1:-} == pair ]]; then exec python3 -B oracle/pair.py; fi
exec python3 -B oracle/run.py "$@"
