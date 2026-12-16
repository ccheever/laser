#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source ../checks/environment.sh
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
exec python3 oracle/run.py "$@"
