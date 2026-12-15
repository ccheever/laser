set -eu
source "$LANE_ROOT/lane-env.sh"
d="$LANE_ROOT/scratch"
bash oracle/check.sh generator generate.lsrk
node oracle/generate.js
bash oracle/check.sh wire "$d/generator/schema.lsrk" budget.lsrk utf8.lsrk codec.lsrk actor_v2.lsrk
bash oracle/compare.sh wire
cp oracle/page.mjs "$d/generator/"
(cd "$d/wire" && bun ../generator/page.mjs)
python3 oracle/mutate.py generator
python3 oracle/mutate.py wire
bash oracle/measure.sh wire
