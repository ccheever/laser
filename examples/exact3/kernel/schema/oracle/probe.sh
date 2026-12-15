#!/usr/bin/env bash
set -eu
export CARGO_TARGET_DIR="${KMUTATE_ROOT:?}/work" PYTHONDONTWRITEBYTECODE=1
source env.sh
python3 oracle/probe.py
