#!/bin/bash
# @ref LLP 0049.017.011#moving-data-across-branches
# Only the alternative reader gets a new proof. Consume the batch
# artifacts as compiled. Keep their original manifest intact.
set -euo pipefail
folder="$objects/early/loops"
lib="$objects/batch/loops"
core="$objects/open/core"
scripts="$PWD/open"
mkdir "$folder" "$folder/source"
(cd "$lib"; shasum -a 256 -c compiled)
for m in $(cat "$lib/order");do ln "$lib/$m.olean" "$folder";done
"$kit/laser" query entry "$base/trial.lsrk" batch/early.lsrm \
    --proof-input --with-source --with-labels > "$folder/early.quote"
python3 -B open/loops.py "$folder" early
cp batch/ReaderTests.lean "$folder"
cd "$folder"
export LEAN_PATH=.:$core
lean -j2 -M2400 -DwarningAsError=true -o Early.olean Early.lean > Early.log 2>&1 ||
    { cat Early.log;exit 1; }
lean -j2 -M2400 -DwarningAsError=true ReaderTests.lean > ReaderTests.log 2>&1 ||
    { cat ReaderTests.log;exit 1; }
python3 -B "$scripts/audit.py" "$core" --loops "$lib" Early ReaderTests > imports
if grep -Fq 'sorryAx' Early.log;then exit 1;fi
for fact in sameProgram planned moved;do
    grep -Fx "'Early.Trail.Fare.$fact' depends on axioms: [propext, Classical.choice, Quot.sound]" Early.log
done
grep -Fx "'ReaderTests.guards' depends on axioms: [propext, Classical.choice, Quot.sound]" ReaderTests.log
mv Early.lean ReaderTests.lean early.quote source/
echo "$(cat "$lib/order") Early" > order
shasum -a 256 ./*.olean order > compiled
