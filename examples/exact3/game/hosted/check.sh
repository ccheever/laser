#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source oracle/sdk.sh
exec python3 -B oracle/check.py "$@"
