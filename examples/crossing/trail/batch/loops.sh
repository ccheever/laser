#!/bin/bash
# @ref LLP 0049.017.011#reusing-a-loop-before-linking
# Called once before either placement. Never look up a previous build.
set -euo pipefail
kit=$1
objects=$2
mode=$3
case "$mode" in batch|wide|step) ;; *) exit 2 ;; esac
scripts="$PWD/open"
folder="$objects/$mode/loops"
core="$objects/open/core"
mkdir "$folder" "$folder/source"
for name in feed refill;do
    "$kit/laser" query entry "$objects/settle/trial.lsrk" "$mode/$name.lsrm" \
        --proof-input --with-source --with-labels > "$folder/$name.quote"
done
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
export LEAN_PATH=.:$core
for m in $(cat order);do
    lean -j2 -M2400 -DwarningAsError=true -o "$m.olean" "$m.lean" > "$m.log" 2>&1 ||
        { cat "$m.log";exit 1; }
done
lean -j2 -M2400 -DwarningAsError=true Changed.lean > Changed.log 2>&1 ||
    { cat Changed.log;exit 1; }
grep -Fx "'Different.changedSource' depends on axioms: [propext, Classical.choice, Quot.sound]" Changed.log
python3 -B "$scripts/audit.py" "$core" $(cat order) Changed > imports
if grep -Fq 'sorryAx' ./*.log;then exit 1;fi
for m in ElmLoop FirLoop;do
    grep -Fx "'$m.Trail.Feed.runWriter' depends on axioms: [propext, Classical.choice, Quot.sound]" "$m.log"
done
mv ./*.lean ./*.quote source/
shasum -a 256 ./*.olean order > compiled
