#!/bin/sh
set -eu
export TMPDIR=$PWD LASER_CACHE_DIR=$PWD/cache LASER_LEAN_CHECK=$PWD/../freeze/laser-lean-check K=$PWD/../freeze/laser
dest=${1:-native}
"$K" build pyramid.lsrk --release --emit-abi "$dest" --static-lib "$dest"/lib.a --symbol-prefix fern_
otool -tvV "$dest"/lib.a > "$dest"/object.s
