#!/bin/sh
set -eu
cd "$(dirname "$0")"
case "${1:-check}" in
    replay|mutant)
        mkdir -p "$CARGO_TARGET_DIR"
        python3 -Bu oracle/slot_replay.py
        python3 -Bu oracle/dispatch.py fast
        ;;
    build)
        mkdir -p "$CARGO_TARGET_DIR"
        python3 -Bu oracle/dispatch.py build
        ;;
esac
python3 -Bu "${TINY_DRIVER:-../../../game/web/store/oracle/run.py}" "$@"
if [ "$#" -eq 0 ]; then
    python3 -Bu oracle/slot_check.py
fi
