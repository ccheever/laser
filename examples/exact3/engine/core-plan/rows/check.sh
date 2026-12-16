#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ ${1:-} == sweep ]]; then exec python3 -B oracle/sweep.py; fi
exec python3 -B oracle/check.py "$@"
