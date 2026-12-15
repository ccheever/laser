#!/usr/bin/env bash
source "$LANE_ROOT/lane-env.sh"
set -eu
export S=$LANE_ROOT/scratch TMPDIR=$LANE_ROOT/scratch
sed 's/reflected==11/reflected==12/' "$S/gm.lsrk" > "$S/mutant.lsrk"
if "$LASER" test "$S/mutant.lsrk"; then exit 1; fi
