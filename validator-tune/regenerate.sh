#!/bin/sh
# @ref LLP 0002.003#34-producers — replay the selected recipes and proposal without rewriting Lean or copying benchmark executables.
set -eu
cd "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
export LAKE_JOBS=1
export LEAN_NUM_THREADS=1
export PYTHONDONTWRITEBYTECODE=1
../validator-clean/regenerate.sh
python3 screen.py prepare --inputs-only
python3 screen.py transform clean tuned routing addresses flags
python3 screen.py build tuned --inputs-only
python3 certificate.py
# Row-local liveness proposals read by STune/Split/{Values,Memory} (Lean rechecks every row).
python3 STune/Split/Values/demand.py
python3 STune/Split/Memory/scalar-demand.py
shasum -a 256 -c inputs.sha256
