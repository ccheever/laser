#!/bin/sh
# @ref LLP 0002.003#34-producers — regenerate every elaboration input from tracked producers, retaining the closed upstream image.
set -eu
cd "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
export LAKE_JOBS=1
export LEAN_NUM_THREADS=1
export PYTHONDONTWRITEBYTECODE=1
../validator-tune/regenerate.sh
python3 screen.py prepare --inputs-only
python3 screen.py transform tuned shaped shape
python3 screen.py build shaped --inputs-only
python3 certificate.py
# Row-local proposals read by SShape/Split/{Memory,Values} (Lean rechecks every row).
python3 screen.py dump tuned
python3 SShape/Split/Memory/demand.py
python3 SShape/Split/Values/propose.py
shasum -a 256 -c inputs.sha256
