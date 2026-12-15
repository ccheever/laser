set -eu
source /home/ccheever/k-port/lanes/filesystem/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch"
dst="$TMPDIR/overlay"
if ! test -f "$dst/.copied"; then
    mkdir -p "$dst"
    cp -a --reflink=auto "$LANE_ROOT/rust/." "$dst/"
    touch "$dst/.copied"
fi
