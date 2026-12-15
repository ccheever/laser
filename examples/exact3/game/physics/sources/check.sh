#!/bin/sh
set -eu
export PS_CALLER_DIR="$PWD"
cd "$(dirname "$0")"
exec python3 -B oracle/run.py "$@"
