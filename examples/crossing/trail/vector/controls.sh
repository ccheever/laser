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
    if [[ $experiment == wide ]];then facts+=" cache cacheAgain overlap overlapAgain"; fi
fi
cp "$experiment/Controls.lean" "$dir"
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
