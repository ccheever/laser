#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
source ../checks/environment.sh
ulimit -c 0
python3 oracle/run.py "$@"
