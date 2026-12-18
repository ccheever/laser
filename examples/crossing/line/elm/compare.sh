#!/bin/sh
set -eu
. ./env.sh
out=${1:-portable}
"$LASER" build elm.lsrk --release --portable-blocks --codegen-group elm,space \
  --require-object-leaf elm.fit,elm.hit --symbol-prefix elm_ \
  --emit-abi "$out" --static-lib "$out/lib.a"
./test.sh "$out"
