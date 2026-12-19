#!/bin/bash
# @ref LLP 0049.017.011#checking-the-consumer-once
set -euo pipefail
kit=$(cd "$1" && pwd)
objects=$(cd "$2" && pwd)
cd "$(dirname "$0")/.."
export LASER_LEAN_CHECK="$kit/laser-lean-check" ELAN_TOOLCHAIN=leanprover/lean4:v4.36.0
audit="$PWD/open/audit.py"
out="$objects/open"
mkdir "$out" "$out/core" "$out/source"
for name in feed fare; do
    "$kit/laser" query entry elm/trail.lsrk "elm/$name.lsrm" --proof-input --with-source \
        > "$out/core/$name.quote"
done
python3 -B open/stage.py "$out/core"
echo "Building the open consumer"
(
    cd "$out/core"
    export LEAN_PATH=.
    for m in $(cat order client); do
        lean -j2 -M2400 -DwarningAsError=true -o "$m.olean" "$m.lean" > "$m.log" 2>&1 ||
            { cat "$m.log"; exit 1; }
    done
    python3 -B "$audit" . $(cat order client) > imports
    grep -Fxq "'Sequence.mixed' depends on axioms: [propext, Classical.choice, Quot.sound]" Sample.log
    if grep -Fq 'sorryAx' ./*.log; then exit 1; fi
    cat Application.log Sample.log
    mv ./*.lean ./*.quote ../source/
    shasum -a 256 ./*.olean > ../compiled
    python3 -B "$audit" . > ../files
    wc -l ../compiled
)
for route in x6 x7; do
    echo "Binding $route"
    bash switch/replay.sh "$kit" "$objects" "$route"
    (cd "$out/core"; shasum -a 256 -c ../compiled > "../$route/reused"
        python3 -B "$audit" . | cmp - ../files)
done
echo "Same consumer artifacts after both bindings"
