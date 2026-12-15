#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
exec python3 ../api/oracle/check.py "$@"
