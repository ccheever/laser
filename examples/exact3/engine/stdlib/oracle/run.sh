set -eu
source "$LANE_ROOT/lane-env.sh"
driver="$LANE_ROOT/laser/examples/exact3/engine/wire/oracle"
d="$LANE_ROOT/scratch/stdlib"
mkdir -p "$d"
node tables.js >"$d/tables.lsrk"
bash "$driver/check.sh" stdlib "$d/tables.lsrk" utf8.lsrk decimal.lsrk text.lsrk number.lsrk time.lsrk tests.lsrk
bash "$driver/compare.sh" stdlib
python3 "$driver/mutate.py" stdlib
bash "$driver/measure.sh" stdlib
