#!/usr/bin/env bash
source ../oracle/environment.sh
export AT_WORK="$AT_WORK/catalogue"
mkdir -p "$AT_WORK"
exec python3 -B oracle/check.py "$@"
