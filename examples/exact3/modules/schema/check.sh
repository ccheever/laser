#!/bin/bash
set -eu
cd "$(dirname "$0")"
source oracle/environment.sh
if [ "$#" -eq 1 ] && [ "$1" = providers ]; then exec python3 -B oracle/providers.py; fi
if [ "$#" -eq 1 ] && [ "$1" = cli ]; then exec python3 -B oracle/cli.py cli; fi
python3 -B oracle/run.py "$@"
if [ "$#" -eq 0 ] || [ "$1" = k ]; then
    python3 -B oracle/providers.py "$@"
    exec python3 -B oracle/cli.py "$@"
fi
