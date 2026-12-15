#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
bash join.sh >camera.lsrk
cat oracle/private.lsrk >>camera.lsrk
"$LASER" build camera.lsrk --lean --dev --emit-abi abi > build.log
python3 oracle/mutant.py
