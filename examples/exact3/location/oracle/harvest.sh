#!/usr/bin/env bash
set -eu
export LOC_ORACLE="$PWD/oracle"
python3 oracle/prepare.py
python3 oracle/rust.py harvest
"$S/harvest" "$S/vectors.bin"
