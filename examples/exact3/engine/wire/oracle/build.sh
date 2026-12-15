set -eu
source "$LANE_ROOT/lane-env.sh"
d="$LANE_ROOT/scratch"
bash oracle/check.sh generator records.lsrk generate.lsrk "$d/wire/page.lsrk"
node oracle/generate.js
bash oracle/check.sh wire records.lsrk "$d/generator/schema.lsrk" budget.lsrk vendor/base/text.lsrk utf8.lsrk codec.lsrk actor_v2.lsrk oracle/replay.lsrk "$d/wire/vectors.lsrk"
