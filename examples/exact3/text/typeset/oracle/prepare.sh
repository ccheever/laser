#!/bin/bash
set -eu
source "${LANE_ROOT:?}/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/text/typeset"
source oracle/env.sh typeset
src=$PWD
mkdir -p "$d/src/bin"
cp oracle/adapter/pack.rs oracle/memory.rs "$d/src/"
cp oracle/record.rs "$d/src/bin/"
python3 oracle/join.py "$d/typeset.lsrk"
cd "$d"
python3 "$src/oracle/harvest.py"
cargo run --offline --locked --release --bin record
python3 "$src/oracle/embed.py" TYPESET
cat typeset.lsrk "$src/tests.lsrk" vectors.lsrk "$src/oracle/replay.lsrk" > replay.lsrk
