#!/bin/bash
set -eu
cd "$(dirname "$0")"
exec python3 ../media/oracle/run.py "$@"
