#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
source ../checks/environment.sh
exec python3 -B oracle/run.py "$@"
