#!/usr/bin/env bash
# Alternate the two builds of build.sh, four processes each, keeping each
# process's raw output; done.txt records the load when the runs finished.
set -euo pipefail
cd "$LANE_ROOT/scratch/$1-bench"
for i in 1 2 3 4; do
    ./stock > stock-$i.txt
    ./kbench > k-$i.txt
done
uptime > done.txt
