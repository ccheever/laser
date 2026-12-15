#!/bin/bash
source /Users/ccheever/k-port/lanes/kernel-schema/lane-env.sh
set -eu
cd "$(dirname "$0")"
source env.sh
if [[ ${1:-} == bench ]]; then
  bash oracle/bench.sh
else
  python3 oracle/evidence.py
fi
