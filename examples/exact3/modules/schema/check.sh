#!/bin/bash
set -eu
cd "$(dirname "$0")"
source oracle/environment.sh
if [ "$#" -eq 1 ] && [ "$1" = providers ]; then exec python3 -B oracle/providers.py; fi
python3 -B oracle/run.py "$@"
if [ "$#" -eq 0 ]; then exec python3 -B oracle/providers.py; fi
if [ "$1" = k ]; then exec python3 -B oracle/providers.py k; fi
