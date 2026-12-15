#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
source checks/environment.sh
if [[ $# -ne 0 ]]; then
    checks/check.sh "$@"
else
    python3 oracle/index.py
fi
