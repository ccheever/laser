#!/bin/sh
set -eu
cd "$(dirname "$0")"
python3 -Bu "${TINY_DRIVER:-../../../game/web/store/oracle/run.py}" "$@"
if [ "$#" -eq 0 ]; then
    python3 -Bu oracle/slot_check.py
fi
