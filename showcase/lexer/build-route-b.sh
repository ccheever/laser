#!/bin/sh
# @ref LLP 0002.003#34-producers — elaborate each file reader from its own package directory after regenerating pinned inputs.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
export LAKE_JOBS=1
export LEAN_NUM_THREADS=1
"$root/showcase/lexer/regenerate-route-b.sh"
for package in validator-inline validator-promote validator-clean validator-tune validator-shape; do
    (cd "$root/$package" && lake build)
done
