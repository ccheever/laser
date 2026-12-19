#!/bin/bash
# @ref LLP 0049.017.011#reusing-a-loop-before-linking
# Called once before either placement. Never look up a previous build.
set -euo pipefail
kit=$1
objects=$2
mode=$3
case "$mode" in batch|wide|step|reopen) ;; *) exit 2 ;; esac
scripts="$PWD/open"
folder="$objects/$mode/loops"
core="$objects/open/core"
mkdir "$folder" "$folder/source"
# @ref LLP 0049.017.011#moving-blocks-between-proved-boundaries
names=(feed refill)
tests=(Changed)
if [[ $mode == wide || $mode == step ]];then tests+=(RouteTests);fi
if [[ $mode == reopen ]];then
    cp reopen/CheckMotion.lean "$folder"
    tests+=(CheckMotion)
fi
if [[ $mode == step ]];then
    names+=(reordered)
    tests+=(OtherLoop)
fi
for name in "${names[@]}";do
    "$kit/laser" query entry "$objects/settle/trial.lsrk" "$mode/$name.lsrm" \
        --proof-input --with-source --with-labels > "$folder/$name.quote"
done
if [[ $mode == batch ]];then
    cp batch/RegionTests.lean "$folder"
    tests+=(RegionTests)
    "$kit/laser" query entry "$objects/settle/trial.lsrk" vector/fare.lsrm \
        --proof-input --with-source --with-labels > "$folder/fare.quote"
fi
# Same machine words, different portable answer. Only quote the change.
python3 -B - "$objects/settle/trial.lsrk" "$folder/source/changed.lsrk" <<'PY'
from pathlib import Path
import sys
source = Path(sys.argv[1]).read_text()
line = "if trail[n-1]==x: remove=1"
if source.count(line) != 2:
    raise ValueError("expected feed and refill cancellation")
Path(sys.argv[2]).write_text(source.replace(line, line[:-1]+"0", 1))
PY
"$kit/laser" query entry "$folder/source/changed.lsrk" "$mode/feed.lsrm" \
    --proof-input --with-source --with-labels > "$folder/changed.quote"
python3 -B open/loops.py "$folder" "$mode"
cd "$folder"
# @ref LLP 0049.017.011#restoring-room-after-a-pop
audit=("$core")
if [[ $mode == reopen ]];then
    lib="$objects/batch/loops"
    (cd "$lib"; shasum -a 256 -c compiled)
    audit+=(--replace-writers "$lib")
    for m in $(cat "$lib/order");do
        case "$m" in ElmLoop|FirLoop) continue ;; esac
        ln "$lib/$m.olean" .
        echo "$m" >> inherited
    done
fi
export LEAN_PATH=.:$core
for m in $(cat order);do
    lean -j2 -M2400 -DwarningAsError=true -o "$m.olean" "$m.lean" > "$m.log" 2>&1 ||
        { cat "$m.log";exit 1; }
done
for m in "${tests[@]}";do
    lean -j2 -M2400 -DwarningAsError=true "$m.lean" > "$m.log" 2>&1 ||
        { cat "$m.log";exit 1; }
done
grep -Fx "'Different.changedSource' depends on axioms: [propext, Classical.choice, Quot.sound]" Changed.log
python3 -B "$scripts/audit.py" "${audit[@]}" $(cat order) "${tests[@]}" > imports
if grep -Fq 'sorryAx' ./*.log;then exit 1;fi
standard='[propext, Classical.choice, Quot.sound]'
writers=(ElmLoop FirLoop)
if [[ $mode == step ]];then
    writers+=(OtherLoop)
    for fact in moved refusals;do
        grep -Fx "'OtherLoop.$fact' depends on axioms: $standard" OtherLoop.log
    done
fi
# @ref LLP 0049.017.011#moving-data-across-branches
if [[ $mode == batch ]];then
    for fact in portable machine;do
        grep -Fx "'FareLoop.Trail.Fare.$fact' depends on axioms: $standard" FareLoop.log
    done
    for fact in sameProgram planned moved;do
        grep -Fx "'Selected.Trail.Fare.$fact' depends on axioms: $standard" Selected.log
    done
    for fact in reverse duplicate incomplete missing;do
        grep -Fx "'Motion.$fact' depends on axioms: $standard" RegionTests.log
    done
    grep -Fx "'ArmBlock.Region.atReturn' depends on axioms: $standard" Region.log
    grep -Fx '[]' Selected.log
    grep -Fx "'ArmBlock.Region.transfer' depends on axioms: $standard" Region.log
    grep -Fx "'ArmBlock.Region.certify' depends on axioms: $standard" CompareBlocks.log
elif [[ $mode == reopen ]];then
    # @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
    grep -Fx "'ElmLoop.Trail.Feed.clamp32' depends on axioms: [propext, Quot.sound]" ElmLoop.log
    for fact in bump rebuilt closed;do
        grep -Fx "'ElmLoop.Trail.Feed.$fact' depends on axioms: $standard" ElmLoop.log
    done
    for fact in reverse duplicate incomplete missing wrongExit;do
        grep -Fx "'Motion.$fact' depends on axioms: $standard" CheckMotion.log
    done
else
    for fact in transfer redirect;do
        grep -Fx "'ArmBlock.Fragment.$fact' depends on axioms: $standard" MoveCut.log
    done
fi
for m in "${writers[@]:1}";do
    for fact in sameProgram rerouted;do
        grep -Fx "'$m.Trail.Feed.$fact' depends on axioms: $standard" "$m.log"
    done
done
for m in "${writers[@]}";do
    grep -Fx "'$m.Trail.Feed.runWriter' depends on axioms: $standard" "$m.log"
done
if [[ $mode == reopen ]];then
    cat inherited order > full
    mv full order
fi
mv ./*.lean ./*.quote source/
shasum -a 256 ./*.olean order > compiled
