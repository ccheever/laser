#!/bin/bash
set -eu
cd "$(dirname "$0")"
exec python3 "../../wire/oracle/run.py" style "$@"
