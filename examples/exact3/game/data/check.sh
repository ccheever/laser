#!/bin/bash
set -euo pipefail
source /Users/ccheever/k-port/lanes/game-data/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/data"
export TMPDIR="$LANE_ROOT/scratch"
export S="$(mktemp -d "$TMPDIR/check.XXXXXX")"
echo "$S"
cp "$KPORT/compiler-pin" "$S/compiler-pin"
# Link the unchanged snapshot functions up to the unused case conversion tables.
sed '/^\/\/ Case data/,$d' vendor/base/001/text.lsrk > "$S/gd.lsrk"
cat $(cat modules) >> "$S/gd.lsrk"
if [[ ${1:-} == bench ]]; then
    exec bash oracle/bench.sh
fi
trap 'python3 oracle/evidence.py "$?"' EXIT
(cd "$LANE_ROOT/rust/game"; cargo test -p exact-game-data --offline --locked) > "$S/stock.log"
bash oracle/vectors.sh
python3 oracle/replay.py
cat "$S/gd.lsrk" tests/*.lsrk > "$S/private.lsrk"
cat "$S/private.lsrk" "$S/replay.lsrk" > "$S/suite.lsrk"
"$LASER" test "$S/suite.lsrk" --target=native64 | tee "$S/test.log"
bash oracle/check.sh
bash oracle/adapter/run.sh
python3 oracle/mutate.py > "$S/mutants.log"
grep -c '^refused' "$S/mutants.log"
cmp "$KPORT/compiler-pin" "$S/compiler-pin"
