set -eu
source "$LANE_ROOT/lane-env.sh"
driver="$LANE_ROOT/laser/examples/exact3/engine/wire/oracle"
bash "$driver/check.sh" op vendor/base/text.lsrk json.lsrk diag.lsrk request.lsrk records.lsrk envelope.lsrk oracle/replay.lsrk "$LANE_ROOT/scratch/op/vectors.lsrk"
