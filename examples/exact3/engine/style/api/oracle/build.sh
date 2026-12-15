set -eu
source "$LANE_ROOT/lane-env.sh"
driver="$LANE_ROOT/laser/examples/exact3/engine/wire/oracle"
bash "$driver/check.sh" style vendor/base/text.lsrk json.lsrk style.lsrk oracle/replay.lsrk "$LANE_ROOT/scratch/style/vectors.lsrk"
