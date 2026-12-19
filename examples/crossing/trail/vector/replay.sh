#!/bin/bash
# @ref LLP 0049.017.011#replacing-the-reader
# Use the same compiler, contract, source and compiled consumers as wrap.
set -euo pipefail
export kit=$(cd "$1" && pwd)
export objects=$(cd "$2" && pwd)
export base="$objects/settle"
export LASER_LEAN_CHECK="$kit/laser-lean-check" ELAN_TOOLCHAIN=leanprover/lean4:v4.36.0
cd "$(dirname "$0")/.."
# @ref LLP 0049.017.011#replacing-the-writer
case "${3:-vector}" in
    vector|batch|early|wide|step|reopen) experiment=${3:-vector} ;;
    *) exit 2 ;;
esac
export comparison_mode="$experiment"
if (( $# > 3 ));then
    [[ $# == 4 && $experiment == reopen && $4 == layout ]] || exit 2
    comparison_mode=layout
fi
folder="$objects/$experiment"
mkdir "$folder"
comparison="$objects/outer/libpaired.a"
# @ref LLP 0049.017.011#moving-data-across-branches
if [[ $experiment == early ]];then
    comparison="$objects/batch/libpaired.a"
    bash batch/early.sh
elif [[ $experiment != vector ]];then
    # @ref LLP 0049.017.011#reusing-a-loop-before-linking
    # @ref LLP 0049.017.011#restoring-room-after-a-pop
    bash batch/loops.sh "$kit" "$objects" "$experiment"
    flags=(--cfg compare_batch)
    if [[ $experiment == wide || $experiment == step || $experiment == reopen ]]; then
        flags+=(--cfg compare_wide)
        if [[ $experiment == reopen ]];then flags+=(--cfg compare_reopen);fi
        if [[ $experiment == step ]]; then flags+=(--cfg compare_step); fi
        export TRAIL_RETAINED="$folder/retained.rs"
        python3 -B wide/retain.py > "$TRAIL_RETAINED"
    fi
    comparison="$folder/libpaired.a"
    rustc +1.99.1 --crate-type=staticlib --edition=2021 -Clto=fat -Copt-level=3 \
        -Ctarget-cpu=native -Ccodegen-units=1 -Cpanic=abort "${flags[@]}" \
        wrap/paired.rs -o "$comparison"
fi
build_position() {
    export placement="$1"
    root="$folder/$placement"
    mkdir "$root"
    ln -s "$comparison" "$root/libpaired.a"
    for item in prepare.h shared shared.sum;do
        ln -s "$objects/outer/$item" "$root/$item"
    done
    ln -s "$base" "$root/input"
    ln -s "$objects/open/core" "$root/core"
    freeze() {
        (cd "$kit"; shasum -a 256 laser laser-lean-check)
        (cd "$base"; shasum -a 256 trial.lsrk terms abi/libk.a)
        (cd "$root"; shasum -a 256 prepare.h libpaired.a)
        if [[ $experiment != vector ]];then (cd "$folder/loops"; shasum -a 256 -c compiled);fi
        (cd "$root/core"; shasum -a 256 -c ../compiled)
        (cd "$base/shared"; shasum -a 256 -c ../shared.sum)
        (cd "$root/shared"; shasum -a 256 -c ../shared.sum)
    }
    freeze > "$root/frozen"
    for route in x6 x7;do
        export route
        dir="$root/$route"
        mkdir "$dir"
        bash wrap/build.sh "$dir" "$experiment"
        original="$objects/open/$route"
        writer=switch/feed.lsrm
        second=switch/revisit.lsrm
        if [[ $route == x7 ]];then
            writer="$original/refill.lsrm"
            second="$original/revisit.lsrm"
        fi
        reader=elm/fare.lsrm
        first=charge/reg.lsrm
        outer=wrap/settle.lsrm
        # @ref LLP 0049.017.011#carrying-state-through-blocks
        feed=elm/feed.lsrm
        if [[ $experiment != vector ]];then
            previous="$objects/vector/$placement/$route"
            if [[ $experiment == early || $experiment == wide || $experiment == step || $experiment == reopen ]];then
                previous="$objects/batch/$placement/$route"
                feed=batch/feed.lsrm
                writer=batch/refill.lsrm
                if [[ $experiment == step ]];then
                    previous="$objects/wide/$placement/$route"
                    feed=wide/feed.lsrm
                    writer=wide/refill.lsrm
                fi
                if [[ $route == x7 ]];then writer="$previous/refill.lsrm"; fi
            fi
            reader=vector/fare.lsrm
            first="$previous/reg.lsrm"
            second="$previous/revisit.lsrm"
            outer="$previous/settle.lsrm"
        fi
        "$kit/laser" query entry "$base/trial.lsrk" --compose settle --providers feed,fare,refill \
            --body "$feed" --body "$reader" --body "$writer" --body "$second" \
            --body "$first" --body "$outer" --symbol-prefix base_ \
            --require-linked-entries "$dir/joint" --json > "$dir/previous.json"
        if [[ $experiment != vector ]];then
            writer="$experiment/refill.lsrm"
            if [[ $experiment == early ]]; then writer=batch/refill.lsrm; fi
            if [[ $route == x7 ]]; then writer="$dir/refill.lsrm"; fi
        fi
        bash vector/controls.sh "$dir" "$writer" "$experiment"
        freeze > "$dir/reused"
        cmp "$root/frozen" "$dir/reused"
        echo "$placement $route shared inputs and previous graph checked"
    done
}
build_position front > "$folder/front.log" 2>&1 &
child=$!
build_position back > "$folder/back.log" 2>&1 &
other=$!
status=0
wait "$child" || status=1
wait "$other" || status=1
cat "$folder/"{front,back}.log
if ((status)); then exit 1;fi
python3 -B vector/positions.py "$comparison_mode" "$folder"
python3 -B vector/paired.py "$experiment" "$folder" "$folder/timings.jsonl.gz" > "$folder/report"
cat "$folder/report"
