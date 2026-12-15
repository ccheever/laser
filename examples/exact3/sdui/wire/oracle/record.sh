#!/bin/bash
source /home/ccheever/k-port/lanes/sdui-wire/lane-env.sh
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$LANE_ROOT/scratch"
s="$TMPDIR"
r="$LANE_ROOT/rust/sdui/wire"
mkdir -p "$s/ref" "$s/abi"
sed -e "s|@WIRE@|$r|g" -e "s#@DIR@#$PWD#g" oracle/Cargo.in >"$s/ref/Cargo.toml"
cp oracle/Cargo.lock "$s/ref/"
python3 oracle/harvest.py
cd "$s/ref"
export RUSTFLAGS="-Lnative=$s/abi"
cargo run --release --locked --offline --bin record >"$s/vectors.bin"
