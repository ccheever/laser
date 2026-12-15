#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
source ./environment.sh
python3 oracle/run.py "$@"
