#!/bin/sh
set -eu
if [ "$#" -ne 0 ]; then
    echo 'collect2.sh takes no arguments' >&2
    exit 1
fi
pmu_here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
if [ -e "$pmu_here/collected2" ] || [ -L "$pmu_here/collected2" ]; then
    echo "Refusing to overwrite existing output: $pmu_here/collected2" >&2
    exit 1
fi
exec python3 "$pmu_here/collect2.py"
