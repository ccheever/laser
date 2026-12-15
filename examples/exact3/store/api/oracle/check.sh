# Sourced by a crate's check.sh after lane-env.sh.
mode=$1
common="$LANE_ROOT/laser/examples/exact3/store/api/oracle"
S="$LANE_ROOT/scratch/check-$id"
if [ "$mode" = bench ] && [ -x "$S/$id-release" ]; then
    cd "$S"
    python3 "$common/time.py" "$id"
    exit
fi
start_pin=$(cat "$KPORT/compiler-pin")
source "$common/setup.sh"
source "$common/run.sh" "$id"
if [ "$id" = gd ]; then
    (source "$dir/oracle/names.sh") | tee "$id-names.log"
fi
(source "$dir/oracle/adapter/run.sh") 2>&1 | tee "$id-integration.log"
test "$start_pin" = "$(cat "$KPORT/compiler-pin")"
python3 "$common/evidence.py" "$id" "$dir"
if [ "$mode" = bench ]; then python3 "$common/time.py" "$id"; fi
