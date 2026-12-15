set -eu
source "$LANE_ROOT/lane-env.sh"
driver="$LANE_ROOT/laser/examples/exact3/engine/wire/oracle"
d="$LANE_ROOT/scratch/stdlib"
bash "$driver/check.sh" stdlib records.lsrk vendor/base/text.lsrk vendor/num/decimal.lsrk decimal.lsrk text.lsrk number.lsrk time.lsrk tests.lsrk oracle/replay.lsrk "$d/vectors.lsrk"
