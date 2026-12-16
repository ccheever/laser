#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
python3 -B oracle/run.py "$@"
if [ "$#" -eq 0 ] || [ "$1" = k-only ]; then
  python3 -B shared/check.py
fi
