#!/bin/bash
# @ref LLP 0049.017.011#following-the-outer-call
# Run from examples/crossing/trail after compose/replay.sh.
set -euo pipefail
dir=$1
original="$objects/open/$route"
writer=switch/feed.lsrm
second=switch/revisit.lsrm
if [[ $route == x7 ]]; then
    writer="$original/refill.lsrm"
    second="$original/revisit.lsrm"
fi
graph() {
    "$kit/laser" query entry "$base/trial.lsrk" --compose settle --providers feed,fare,refill \
        --body elm/feed.lsrm --body elm/fare.lsrm --body "$writer" --body "$second" \
        --body charge/reg.lsrm --body "$1" --symbol-prefix elm_ --json "${@:2}"
}
outer=wrap/settle.lsrm
graph "$outer" > "$dir/plan.json"
scripts="$PWD/wrap"
(cd "$dir"; python3 -B "$scripts/listing.py")
inputs=(-std=c11 -Wall -Wextra -Werror -I. -I"$base/abi" charge/compare.c -DSWITCH_WRITER
        -DCHECK_SETTLE -DCHECK_OUTER charge/upper.S wrap/dirty.S "$dir/program.S"
        -I"$dir/.." wrap/paired.c "$objects"/{rain,gold}.o "$dir/../libpaired.a" "$base/abi/libk.a")
clang -O3 "${inputs[@]}" -o "$dir/joint"
graph "$outer" --require-linked-entries "$dir/joint" > "$dir/linked.json"
llvm-objdump -d --disassemble-symbols=_elm_charge,_elm_revisit,_elm_feed,_elm_refill,_elm_fare,_elm_settle \
    "$dir/joint" > "$dir/linked.txt"
(cd "$dir"; python3 -B "$scripts/listing.py" check)
inspect() {
    "$kit/laser" query entry "$base/trial.lsrk" "$1" --symbol-prefix elm_ \
        --require-linked-entries "$dir/joint" --also-entry elm/fare.lsrm \
        --with-caller "$2" --proof-input --with-source --with-labels
}
inspect elm/feed.lsrm charge/reg.lsrm > "$dir/elm.lean"
inspect "$writer" "$second" > "$dir/fir.lean"
bash open/bind.sh "$dir" "$route"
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

(cd "$dir"; python3 -B "$scripts/variants.py" > cases)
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
clang -O1 -fsanitize=address,undefined -fno-sanitize-recover=all "${inputs[@]}" -o "$dir/san"
"$dir/san"
