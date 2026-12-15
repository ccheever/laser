set -eu
source /home/ccheever/k-port/lanes/filesystem/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/filesystem"
while read -r name; do
    cat "$name.lsrk"
    echo
done < order > "$LANE_ROOT/scratch/fs.lsrk"
