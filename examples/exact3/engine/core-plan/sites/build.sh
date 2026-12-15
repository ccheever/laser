#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
work="$CARGO_TARGET_DIR/sites"
mkdir -p "$work"
export TMPDIR="$work"
cp ../types.lsrk "$work/"
python3 -B -c 'from oracle.join import join; print(join(native=True))' >"$work/query.lsrk"
cd "$work"
"$LASER" build query.lsrk --release --lean --emit-abi abi --static-lib abi/libcpsites.a
