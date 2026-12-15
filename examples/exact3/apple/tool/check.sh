#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source "./oracle/environment.sh"
exec python3 -B oracle/combined.py "$@"
