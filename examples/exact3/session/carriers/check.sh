#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
source ../checks/environment.sh
export CARGO_NET_OFFLINE=true
exec python3 oracle/run.py "$@"
