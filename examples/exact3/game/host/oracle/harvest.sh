source /home/ccheever/k-port/lanes/game-host/lane-env.sh
set -eu
cd "$LANE_ROOT/scratch"
export GH_INPUT="$PWD/inputs" H="$LANE_ROOT/laser/examples/exact3/game/host"
python3 "$H/oracle/workspace.py" observed
: > inputs
cd observed
python3 "$H/oracle/harvest.py"
cargo test --locked --offline -p exact-game-host -- --test-threads=1 > ../observed.log 2>&1 || { head -50 ../observed.log; exit 1; }
grep 'test result' ../observed.log
ls -lh ../inputs
