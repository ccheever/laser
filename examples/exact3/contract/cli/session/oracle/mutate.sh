#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
python3 oracle/pilot.py
python3 -u oracle/sweep.py "$@"
