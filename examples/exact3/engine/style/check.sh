#!/bin/bash
set -eu
cd "$(dirname "$0")"
python3 oracle/run.py "$@"
if [ "$#" -eq 0 ]; then
    exec python3 oracle/recheck.py
fi
