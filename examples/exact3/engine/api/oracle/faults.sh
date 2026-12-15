#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source oracle/env.sh
bash oracle/pilot.sh
if [[ $# == 0 ]]; then
    bash oracle/sweep.sh $(cat order) oracle/matrix.lsrk
else
    bash oracle/sweep.sh "$@"
fi
python3 oracle/results.py "$@"
