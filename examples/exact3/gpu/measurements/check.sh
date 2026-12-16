#!/bin/sh
set -eu
export PYTHONOPTIMIZE=0
cd "$(dirname "$0")"
exec python3 -B oracle/check.py "$@"
