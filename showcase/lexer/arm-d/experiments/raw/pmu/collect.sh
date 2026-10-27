#!/bin/sh
# @ref LLP 0002.003#36-benchmark-discipline — collect only pinned dev inputs and unproved images.
set -eu
if [ "$#" -ne 0 ]; then
    echo 'collect.sh takes no arguments' >&2
    exit 2
fi
task_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
if [ -e "$task_dir/collected" ] || [ -L "$task_dir/collected" ]; then
    echo "Refusing to overwrite existing output: $task_dir/collected" >&2
    exit 2
fi
exec python3 "$task_dir/collect.py"
