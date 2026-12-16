#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
source ./environment.sh
case "${1:-all}" in
    all|compare)
        python3 -B oracle/test_counts.py
        python3 -B oracle/test_install.py
        ;;
esac
python3 -B oracle/run.py "$@"
