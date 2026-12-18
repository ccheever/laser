#!/bin/sh
set -eu
. ./env.sh
out=${1:-native}
if [ "$#" -gt 0 ]; then shift; fi
"$LASER" build elm.lsrk --release --prove-asm --asm-only elm.scan,elm.finish \
  --codegen-group elm,space --require-object-leaf elm.fit,elm.hit \
  --require-loop-words elm.fit=elm.scan+elm.finish@31 \
  --symbol-prefix elm_ --emit-abi "$out" --static-lib "$out/lib.a" "$@"
python3 check.py "$out"
