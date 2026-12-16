#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
python3 oracle/check.py "$@"
case "${1:-check}" in check|record) python3 oracle/substitute.py ;; esac
