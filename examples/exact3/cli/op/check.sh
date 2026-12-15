#!/bin/bash
set -eu
cd "$(dirname "$0")"
exec python3 "../../engine/wire/oracle/run.py" op "$@"
