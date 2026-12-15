set -eu
source "$LANE_ROOT/lane-env.sh"
bin="$CARGO_TARGET_DIR/release/bench_$1"
cd "$LANE_ROOT/scratch/$1"
"$bin" pairs
for mode in rust k; do
  /usr/bin/time -l "$bin" "$mode" 2>"$mode.rss"
  grep 'maximum resident' "$mode.rss"
done
