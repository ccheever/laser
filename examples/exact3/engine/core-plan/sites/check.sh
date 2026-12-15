#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ $# == 0 ]]; then
    python3 -B oracle/seeded.py
fi
exec python3 -B oracle/check.py "$@"
