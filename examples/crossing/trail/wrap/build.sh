#!/bin/bash
# @ref LLP 0049.017.011#following-the-outer-call
# Run from examples/crossing/trail after compose/replay.sh.
set -euo pipefail
dir=$1
# @ref LLP 0049.017.011#moving-data-across-branches
experiment=${2:-}
writers=$experiment
if [[ $experiment == early ]]; then writers=batch; fi
# @ref LLP 0049.017.011#restoring-room-after-a-pop
paired=0
case "$writers" in batch|wide|step|reopen) paired=1 ;; esac
original="$objects/open/$route"
writer=switch/feed.lsrm
second=switch/revisit.lsrm
if [[ $route == x7 ]]; then
    writer="$original/refill.lsrm"
    second="$original/revisit.lsrm"
fi
# @ref LLP 0049.017.011#replacing-the-reader
feed=elm/feed.lsrm
reader=elm/fare.lsrm
first=charge/reg.lsrm
outer=wrap/settle.lsrm
if [[ $experiment == vector || $paired == 1 ]]; then
    # The only edits to the callers are their transitive scratch lists.
    reader=vector/fare.lsrm
    if [[ $experiment == early ]]; then reader=batch/early.lsrm; fi
    python3 -B vector/scratch.py "$dir" "$reader" "$first" "$second" "$outer"
    first="$dir/reg.lsrm"
    second="$dir/revisit.lsrm"
    outer="$dir/settle.lsrm"
    previous="$objects/outer/$route"
    # @ref LLP 0049.017.011#replacing-the-writer
    if ((paired)); then
        previous="$objects/vector/$placement/$route"
        python3 -B batch/scratch.py batch "$previous" "$first" "$second" "$outer"
        feed="$writers/feed.lsrm"
        writer="$writers/refill.lsrm"
        if [[ $experiment == early || $experiment == reopen ]]; then previous="$objects/batch/$placement/$route"; fi
        if [[ $route == x7 ]]; then
            awk '{print} /str x6,/ {print "\t\tmov x7,x6\n\t\tmov w6,#0"; n++}
                END {exit n!=2}' "$writer" > "$dir/refill.lsrm"
            writer="$dir/refill.lsrm"
        fi
        # @ref LLP 0049.017.011#carrying-state-through-blocks
        if [[ $2 == wide || $2 == step ]]; then
            previous="$objects/batch/$placement/$route"
            python3 -B batch/scratch.py wide "$previous" "$first" "$second" "$outer"
            # @ref LLP 0049.017.011#forwarding-facts-through-edits
            if [[ $2 == step ]]; then
                previous="$objects/wide/$placement/$route"
                for f in "$first" "$second" "$outer";do cmp "$f" "$previous/${f##*/}";done
            fi
        fi
    fi
fi
graph() {
    "$kit/laser" query entry "$base/trial.lsrk" --compose settle --providers feed,fare,refill \
        --body "$feed" --body "$reader" --body "$writer" --body "$second" \
        --body "$first" --body "$1" --symbol-prefix elm_ --json "${@:2}"
}
graph "$outer" > "$dir/plan.json"
scripts="$PWD/wrap"
(cd "$dir"; python3 -B "$scripts/listing.py")
program=("$dir/program.S")
if [[ $experiment == vector || $paired == 1 ]]; then
    # Pad only after returns, never inside an inspected entry.
    python3 -B vector/positions.py "${comparison_mode:-$2}" "$previous" "$dir"
    if [[ $placement == front ]]; then
        program=("$dir/candidate.S" "$dir/previous.S")
    else
        program=("$dir/previous.S" "$dir/candidate.S")
    fi
fi
inputs=(-std=c11 -Wall -Wextra -Werror -I. -I"$base/abi" charge/compare.c -DSWITCH_WRITER
        -DCHECK_SETTLE -DCHECK_OUTER charge/upper.S wrap/dirty.S "${program[@]}"
        -I"$dir/.." wrap/paired.c "$objects"/{rain,gold}.o "$dir/../libpaired.a" "$base/abi/libk.a")
if [[ $experiment == vector || $experiment == early ]]; then
    inputs+=(-DCOMPARE_VECTOR vector/time.c upper.S)
fi
if ((paired)); then
    inputs+=(-DCOMPARE_BATCH)
    if [[ $2 == wide || $2 == step || $2 == reopen ]]; then inputs+=(-DCOMPARE_WIDE); fi
    if [[ $2 == reopen ]]; then inputs+=(-DCOMPARE_REOPEN); fi
    if [[ $2 == step ]]; then inputs+=(-DCOMPARE_STEP); fi
fi
clang -O3 "${inputs[@]}" -o "$dir/joint"
graph "$outer" --require-linked-entries "$dir/joint" > "$dir/linked.json"
llvm-objdump -d --disassemble-symbols=_elm_charge,_elm_revisit,_elm_feed,_elm_refill,_elm_fare,_elm_settle \
    "$dir/joint" > "$dir/linked.txt"
(cd "$dir"; python3 -B "$scripts/listing.py" check)
inspect() {
    "$kit/laser" query entry "$base/trial.lsrk" "$1" --symbol-prefix elm_ \
        --require-linked-entries "$dir/joint" --also-entry "$reader" \
        --with-caller "$2" --proof-input --with-source --with-labels
}
inspect "$feed" "$first" > "$dir/elm.lean"
inspect "$writer" "$second" > "$dir/fir.lean"
bash open/bind.sh "$dir" "$route" "${@:2}"
cp compose/ImageCheck.lean wrap/{Final,Witness}.lean "$dir"
(
    cd "$dir"
    export LEAN_PATH=.:../shared:../core:../input/shared
    for mod in ImageCheck ImageData Final Witness;do
        lean -j2 -M2400 -DwarningAsError=true -o "$mod.olean" "$mod.lean" > "$mod.log" 2>&1 ||
            { cat "$mod.log";exit 1; }
        cat "$mod.log"
    done
    python3 -B "$scripts/../compose/imports.py" ImageCheck ../input/shared/Use Bound
    python3 -B "$scripts/../compose/imports.py" ImageData ImageCheck ../shared/Outer
    python3 -B "$scripts/../compose/imports.py" Final ImageData ../shared/Failure
    python3 -B "$scripts/../compose/imports.py" Witness Final
    for key in resolved execution rejection; do
        grep -Fxq "'Native.$key' depends on axioms: [propext, Classical.choice, Quot.sound]" Final.log
    done
    grep -Fxq "'Native.both' depends on axioms: [propext, Classical.choice, Quot.sound]" Witness.log
)

outer_source=$(cd "$(dirname "$outer")" && pwd)/settle.lsrm
(cd "$dir"; python3 -B "$scripts/variants.py" "$outer_source" > cases)
while read -r name pos; do
    graph "$dir/$name.lsrm" > "$dir/$name.json"
    if graph "$dir/$name.lsrm" --require-linked-entries "$dir/joint" \
        > "$dir/$name.out" 2> "$dir/$name.err"; then
        echo "unexpected match for $name" >&2
        exit 1
    fi
    test ! -s "$dir/$name.out"
    grep -Fx "query entry: linked _elm_settle differs at word $pos" "$dir/$name.err"
done < "$dir/cases"
(
    cd "$dir"
    export LEAN_PATH=.:../shared:../core:../input/shared
    python3 -B "$scripts/variants.py" verify > Negative.lean
    lean -j2 -M2400 -DwarningAsError=true Negative.lean > Negative.log 2>&1 ||
        { cat Negative.log;exit 1; }
    test "$(grep -c '^theorem wrong_' Negative.lean)" = 8
    if grep -Fq 'sorryAx' ./*.log;then exit 1;fi
    cat Negative.log
)
"$dir/joint"
if [[ $experiment == step || $experiment == reopen ]]; then inputs+=(-DCHECK_SPLITS); fi
clang -O1 -fsanitize=address,undefined -fno-sanitize-recover=all "${inputs[@]}" -o "$dir/san"
if [[ $experiment == step || $experiment == early || $experiment == reopen ]]; then
    graph "$outer" --require-linked-entries "$dir/san" > "$dir/san.json"
    python3 -B - "$dir/linked.json" "$dir/san.json" <<'PY'
import json, sys
from pathlib import Path
def words(path):
    return {p["symbol"]:p["words"] for p in json.loads(Path(path).read_bytes())["procedures"]}
timed, instrumented = map(words, sys.argv[1:])
if len(timed) != 6 or timed != instrumented:
    raise ValueError("different K words in the split trial")
PY
fi
"$dir/san"
if ((paired)); then
    for mode in writer paired; do
        "$dir/san" "$mode" > "$dir/$mode.san.csv"
        test "$(wc -l < "$dir/$mode.san.csv")" -eq 289
        echo "instrumented driver passed $mode, 288 timed tasks"
        if [[ $experiment == reopen ]]; then
            TRAIL_RECOVERY=1 "$dir/san" "$mode" > "$dir/$mode.tight.csv"
            test "$(wc -l < "$dir/$mode.tight.csv")" -eq 289
            grep -q '^tight_round,' "$dir/$mode.tight.csv"
            echo "instrumented driver passed $mode, 288 recovery tasks"
        fi
    done
fi
