#!/bin/bash
# @ref LLP 0049.017.011#replacing-the-reader
set -euo pipefail
dir=$1
src="$PWD/vector"
# @ref LLP 0049.017.011#replacing-the-writer
experiment=$3
facts="small wide mask sum"
proof=ElmFare
if [[ $experiment != vector ]];then
    facts="history historyAgain"
    proof="ElmFeed FirFeed"
    if [[ $experiment == wide || $experiment == step ]];then facts+=" cache cacheAgain overlap overlapAgain"; fi
fi
if [[ $experiment == step ]]; then
    cp wide/Controls.lean "$dir"
    cp step/Pop.lean "$dir"
else
    cp "$experiment/Controls.lean" "$dir"
fi
writer=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
cd "$dir"
export LEAN_PATH=.:../core
python3 -B "$src/controls.py" "$experiment" "$kit" "${dir%/*}" "$writer" > Alternatives.lean
grep '^--' Alternatives.lean
for mod in Alternatives Controls;do
    lean -j2 -M2400 -DwarningAsError=true -o "$mod.olean" "$mod.lean" > "$mod.log" 2>&1 ||
        { cat "$mod.log";exit 1; }
    cat "$mod.log"
done
for fact in $facts;do
    grep -Fxq "'Difference.$fact' depends on axioms: [propext]" Controls.log
done
python3 -B "$src/../compose/imports.py" Alternatives ../core/ArmBlock
python3 -B "$src/../compose/imports.py" Controls $proof Alternatives
# @ref LLP 0049.017.011#forwarding-facts-through-edits
if [[ $experiment == step ]]; then
    lean -j2 -M2400 -DwarningAsError=true -o Pop.olean Pop.lean > Pop.log 2>&1 ||
        { cat Pop.log;exit 1; }
    cat Pop.log
    for fact in survivor survivorAgain both bothAgain lastZero alias; do
        grep -Fxq "'Difference.$fact' depends on axioms: [propext]" Pop.log
    done
    python3 -B "$src/../compose/imports.py" Pop Controls
fi
