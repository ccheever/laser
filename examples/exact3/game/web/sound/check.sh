#!/bin/sh
set -eu
cd "$(dirname "$0")"
exec python3 -Bu "${TINY_DRIVER:-../../../game/web/store/oracle/run.py}" "$@"
