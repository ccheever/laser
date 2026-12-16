#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
source ./environment.sh
exec python3 -B oracle/run.py "$@"
