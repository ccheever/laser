#!/bin/bash
# Refresh one changed provider from the generated shared workspace.
set -euo pipefail
out=$(realpath "${1:?joined workspace}")
name=${2:?provider name}
[[ $name =~ ^[a-z][a-z0-9_]*$ ]]
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)
source "$here/../oracle/compiler.sh"
job=$(mktemp -d "$out/sweep-$name.XXXXXXXX")
cd "$out"
verify_compiler
python3 "$here/../oracle/shared_sweep.py" "$out" --prepare "$name" "$job"
cd "$job"
export PINNED_LASER="$LASER" PINNED_CHECKER="$LASER_LEAN_CHECK"
fast='if [ -n "$LANE_ROOT" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi
export LASER="$PINNED_LASER" LASER_LEAN_CHECK="$PINNED_CHECKER"
cd shared && "$LASER" build '"$name"'_test.lsrk --lean --target=wasm32 --release -o '"$name"'.wasm && node check.mjs '"$name"
full="$fast"' && "$LASER" test '"$name"'_test.lsrk --target=native64'
timeout=180
if [[ $name == runindex ]]; then
    # The 8,000-declaration work bound also runs on the interpreter.
    full+=' --native-timeout-ms 3600000'
    timeout=3800
fi
code=0
kmutate "source/shared/$name.lsrk" --root source --max 40 --jobs 1 --timeout "$timeout" \
    --fast "$fast" --run "$full" --out audit.tsv >run.log 2>&1 || code=$?
cat run.log
verify_compiler
if (( code > 1 )) || [[ ! -s audit.tsv ]]; then exit 1; fi
python3 "$here/../oracle/shared_sweep.py" "$out" --record "$name" "$job"
