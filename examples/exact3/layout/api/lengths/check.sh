#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
exec python3 -B oracle/run_lengths.py "$@"
