#!/bin/sh
# @ref LLP 0002.003#34-producers — replay cleanup and its untrusted proposals without rewriting checked Lean sources.
set -eu
cd "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
export PYTHONDONTWRITEBYTECODE=1
../validator-promote/regenerate.sh
python3 prepare.py --inputs-only
python3 analyze.py --inputs-only
python3 propose-links.py --inputs-only
python3 propose-target-demand.py
shasum -a 256 -c inputs.sha256
