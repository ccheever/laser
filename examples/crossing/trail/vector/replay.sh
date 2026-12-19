#!/bin/bash
# @ref LLP 0049.017.011#replacing-the-reader
# Use the same compiler, contract, source and compiled consumers as wrap.
set -euo pipefail
export kit=$(cd "$1" && pwd)
export objects=$(cd "$2" && pwd)
export base="$objects/settle"
export LASER_LEAN_CHECK="$kit/laser-lean-check" ELAN_TOOLCHAIN=leanprover/lean4:v4.36.0
cd "$(dirname "$0")/.."
mkdir "$objects/vector"
build_position() {
    export placement="$1"
    root="$objects/vector/$placement"
    mkdir "$root"
    for item in prepare.h libpaired.a shared shared.sum;do
        ln -s "$objects/outer/$item" "$root/$item"
    done
    ln -s "$base" "$root/input"
    ln -s "$objects/open/core" "$root/core"
    freeze() {
        (cd "$kit"; shasum -a 256 laser laser-lean-check)
        (cd "$base"; shasum -a 256 trial.lsrk terms abi/libk.a)
        (cd "$root"; shasum -a 256 prepare.h libpaired.a)
        (cd "$root/core"; shasum -a 256 -c ../compiled)
        (cd "$base/shared"; shasum -a 256 -c ../shared.sum)
        (cd "$root/shared"; shasum -a 256 -c ../shared.sum)
    }
    freeze > "$root/frozen"
    for route in x6 x7;do
        export route
        dir="$root/$route"
        mkdir "$dir"
        bash wrap/build.sh "$dir" vector
        original="$objects/open/$route"
        writer=switch/feed.lsrm
        second=switch/revisit.lsrm
        if [[ $route == x7 ]];then
            writer="$original/refill.lsrm"
            second="$original/revisit.lsrm"
        fi
        "$kit/laser" query entry "$base/trial.lsrk" --compose settle --providers feed,fare,refill \
            --body elm/feed.lsrm --body elm/fare.lsrm --body "$writer" --body "$second" \
            --body charge/reg.lsrm --body wrap/settle.lsrm --symbol-prefix base_ \
            --require-linked-entries "$dir/joint" --json > "$dir/previous.json"
        bash vector/controls.sh "$dir" "$writer"
        freeze > "$dir/reused"
        cmp "$root/frozen" "$dir/reused"
        echo "$placement $route shared inputs and previous graph checked"
    done
}
build_position front > "$objects/vector/front.log" 2>&1 &
child=$!
build_position back > "$objects/vector/back.log" 2>&1 &
other=$!
status=0
wait "$child" || status=1
wait "$other" || status=1
cat "$objects/vector/"{front,back}.log
if ((status)); then exit 1;fi
python3 -B vector/positions.py "$objects/vector"
python3 -B vector/paired.py "$objects/vector" "$objects/vector/timings.jsonl.gz" \
    > "$objects/vector/report"
cat "$objects/vector/report"
