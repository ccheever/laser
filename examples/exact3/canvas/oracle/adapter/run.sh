#!/bin/bash
set -euo pipefail
source /home/ccheever/k-port/lanes/canvas-vector/lane-env.sh
dir=$(cd "$(dirname "$0")" && pwd)
crate=$(basename "$(dirname "$(dirname "$dir")")")
work="$LANE_ROOT/scratch/$crate"
export TMPDIR="$LANE_ROOT/scratch" CARGO_TARGET_DIR="$work/target" CARGO_PROFILE_TEST_DEBUG=0
cd "$LANE_ROOT/rust"
mkdir -p "$work/overlay"
cp -a --reflink=auto . "$work/overlay/"
cd "$work/overlay"
rustc --edition 2021 --crate-name "port_$crate" --crate-type=rlib "$1/$crate.rs" -L "$1" -l static=port -o "$work/libport_$crate.rlib"
python3 "$dir/overlay.py"
export RUSTFLAGS="--extern port_$crate=$work/libport_$crate.rlib -L dependency=$work"
export RUSTDOCFLAGS="$RUSTFLAGS"
for package in "exact-$crate" "$2"; do
  cargo test --offline --locked -p "$package" 2>&1 | tee "$work/$package.integration"
done
