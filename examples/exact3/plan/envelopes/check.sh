#!/usr/bin/env bash
export PLAN_SRC="$(cd "$(dirname "$0")/.." && pwd)"
source "$PLAN_SRC/oracle/setup.sh"
exec python3 "$PLAN_SRC/envelopes/oracle/check.py"
