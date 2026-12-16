#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
python3 ../../engine/core-products/oracle/check.py "$@"
case "${1:-check}" in check|record) python3 ../../engine/core-products/oracle/seeds.py ;; esac
case "${1:-check}" in check|record) python3 ../../engine/core-products/oracle/check.py live ;; esac
