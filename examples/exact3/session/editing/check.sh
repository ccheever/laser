#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
source ../checks/environment.sh
python3 oracle/run.py "$@"
