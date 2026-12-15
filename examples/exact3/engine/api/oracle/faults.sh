#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source oracle/env.sh
bash oracle/pilot.sh
if [[ $# == 0 ]]; then set -- $(cat order); fi
bash oracle/sweep.sh "$@"
