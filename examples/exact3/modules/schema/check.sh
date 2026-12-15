#!/bin/bash
set -eu
cd "$(dirname "$0")"
source oracle/environment.sh
exec python3 -B oracle/run.py "$@"
