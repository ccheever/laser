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
elif [[ $experiment == early || $experiment == reopen ]]; then
    cp batch/Controls.lean "$dir"
    if [[ $experiment == early ]];then cp vector/Controls.lean "$dir/ReaderControls.lean";fi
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
# @ref LLP 0049.017.011#moving-data-across-branches
if [[ $experiment == early ]]; then
    lean -j2 -M2400 -DwarningAsError=true ReaderControls.lean > ReaderControls.log 2>&1 ||
        { cat ReaderControls.log;exit 1; }
    for fact in small wide mask sum;do
        grep -Fx "'Difference.$fact' depends on axioms: [propext]" ReaderControls.log
    done
    python3 -B "$src/../compose/imports.py" ReaderControls ElmFare Alternatives
fi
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
# @ref LLP 0049.017.011#reusing-a-loop-before-linking
if [[ $experiment != vector ]];then
    cp "$src/../batch/Boundaries.lean" .
    lean -j2 -M2400 -DwarningAsError=true -o Boundaries.olean Boundaries.lean > Boundaries.log 2>&1 ||
        { cat Boundaries.log;exit 1; }
    for fact in changed boundary delivery;do
        grep -Fx "'Difference.$fact' depends on axioms: [propext, Classical.choice, Quot.sound]" Boundaries.log
    done
    python3 -B "$src/../compose/imports.py" Boundaries Controls FirAccept
fi
# @ref LLP 0049.017.011#moving-blocks-between-proved-boundaries
if [[ $experiment == wide || $experiment == step ]];then
    cp "$src/../batch/Branches.lean" .
    lean -j2 -M2400 -DwarningAsError=true Branches.lean > Branches.log 2>&1 ||
        { cat Branches.log;exit 1; }
    for fact in edits incomplete premature noPublish;do
        grep -Fx "'Difference.$fact' depends on axioms: [propext, Classical.choice, Quot.sound]" Branches.log
    done
    python3 -B "$src/../compose/imports.py" Branches Boundaries
fi
# @ref LLP 0049.017.011#restoring-room-after-a-pop
if [[ $experiment == reopen ]];then
    cp "$src/../reopen/Recovery.lean" "$src/../reopen/Eligible.lean" .
    lean -j2 -M2400 -DwarningAsError=true Eligible.lean > Eligible.log 2>&1 ||
        { cat Eligible.log;exit 1; }
    grep -Fx "'Eligible.first' depends on axioms: [propext]" Eligible.log
    for fact in feed refill;do
        grep -Fx "'Eligible.$fact' depends on axioms: [propext, Classical.choice, Quot.sound]" Eligible.log
    done
    python3 -B "$src/../compose/imports.py" Eligible Boundaries
    lean -j2 -M2400 -DwarningAsError=true Recovery.lean > Recovery.log 2>&1 ||
        { cat Recovery.log;exit 1; }
    for fact in feed refill;do
        grep -Fx "'Recovery.$fact' depends on axioms: [propext, Classical.choice, Quot.sound]" Recovery.log
    done
    python3 -B "$src/../compose/imports.py" Recovery Boundaries
    # @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
    if grep -q $'^\tclamp:$' "$writer";then
        cp "$src/../increment/Edges.lean" .
        lean -j2 -M2400 -DwarningAsError=true Edges.lean > Edges.log 2>&1 ||
            { cat Edges.log;exit 1; }
        for fact in loaded back;do
            grep -Fx "'Edges.$fact' depends on axioms: [propext]" Edges.log
        done
        for fact in feed refill;do
            grep -Fx "'Edges.$fact' depends on axioms: [propext, Classical.choice, Quot.sound]" Edges.log
        done
        python3 -B "$src/../compose/imports.py" Edges Boundaries
    fi
fi
