#!/bin/sh
set -eu
cd "$(dirname "$0")"
python3 -Bu "${TINY_DRIVER:-../../../game/web/store/oracle/run.py}" "$@"
if [ "${1:-}" = build ]; then
    python3 -Bu oracle/directory.py build
fi
if [ "$#" -eq 0 ]; then
    python3 -Bu extend.py trace
    python3 -Bu extend.py window
fi
