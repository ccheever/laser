#!/bin/bash
# @ref LLP 0049.017.011#checking-the-consumer-once
# Called after the inspector has exported both callers of a fresh link.
set -euo pipefail
dir=$1
route=$2
cd "$(dirname "$0")/.."
python3 -B open/stage.py "$dir" Elm "${@:3}"
python3 -B open/stage.py "$dir" Fir "$route" "${@:3}"
scripts="$PWD/open"
cp open/Bound.lean "$dir"
extra=
if [[ "$route" == x7 ]]; then
    cp open/Crossed.lean "$dir"
    extra=Crossed
fi
cd "$dir"
export LEAN_PATH=.:../core
python3 -B "$scripts/check.py" "$route" > bytes
cat bytes
# @ref LLP 0049.017.011#reusing-a-loop-before-linking
audit=(../core)
case "${3:-}" in
    batch|early|wide|step|reopen)
        library=../../loops
        (cd "$library"; shasum -a 256 -c compiled)
        for m in $(cat "$library/order");do ln "$library/$m.olean" .;done
        audit+=(--loops "$library")
        ;;
esac
for m in $(cat Elm Fir) Bound $extra; do
    test ! -e "../core/$m.olean"
    lean -j2 -M2400 -DwarningAsError=true -o "$m.olean" "$m.lean" > "$m.log" 2>&1 ||
        { cat "$m.log"; exit 1; }
done
python3 -B "$scripts/audit.py" "${audit[@]}" $(cat Elm Fir) Bound $extra > imports
if grep -Fq 'sorryAx' ./*.log; then exit 1; fi
standard='[propext, Classical.choice, Quot.sound]'
if [[ ${3:-} == early || ${3:-} == batch || ${3:-} == reopen ]];then
    for fact in matchesReader agrees;do
        grep -Fxq "'Elm.Trail.Fare.$fact' depends on axioms: $standard" ElmFare.log
    done
fi
for tag in Elm Fir; do
    for fact in provider accept refuse; do
        grep -Fxq "'$tag.$fact' depends on axioms: $standard" "${tag}Accept.log"
    done
done
for name in bound stale invalidCounts anySchedule; do
    grep -Fxq "'Trial.$name' depends on axioms: $standard" Bound.log
done
cat Bound.log
if [[ "$route" == x7 ]]; then
    for fact in normalExit rejectedExit; do
        grep -Fxq "'Trial.$fact' depends on axioms: [propext]" Crossed.log
    done
    grep -Fxq "'Trial.wrongMove' depends on axioms: $standard" Crossed.log
    cat Crossed.log
fi
