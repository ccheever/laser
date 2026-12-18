#!/bin/sh
set -eu
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH" LASER_LEAN_CHECK="$PWD/../laser-lean-check" LASER_CACHE_DIR="$PWD/cache"
out=$1
shift
../laser build area.lsrk --release --emit-abi "$out" --static-lib "$out/lib.a" --symbol-prefix opal_ "$@"
