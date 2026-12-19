#!/bin/bash
# @ref LLP 0049.017.011#provider-substitution
set -euo pipefail
kit=$(cd "$1" && pwd)
objects=$(cd "$2" && pwd)
cd "$(dirname "$0")/.."
export LASER_LEAN_CHECK="$kit/laser-lean-check" ELAN_TOOLCHAIN=leanprover/lean4:v4.36.0
# @ref LLP 0049.017.011#checking-the-consumer-once
mode=${3:-legacy}
case "$mode" in
    legacy) dir="$objects/switch" ;;
    x6|x7) dir="$objects/open/$mode" ;;
    *) exit 2 ;;
esac
mkdir "$dir"
# Keep one portable specification. The inspector needs a distinct
# source symbol for each implementation. stage.py compares both exports.
{
    cat elm/trail.lsrk
    sed -n '1,/^  return (as_u64/p' elm/trail.lsrk | sed 's/fn feed(/fn refill(/'
    sed '/^pub fn test_twice/,$d' charge/charge.part
    sed -n '/^@export_abi/,/^  return Receipt/p' charge/charge.part |
        sed -e 's/fn charge(/fn revisit(/' -e 's/=feed(/=refill(/'
    sed -n '/^pub fn test_twice/,$p' charge/charge.part | sed 's/second=charge(/second=revisit(/'
    cat switch/hot.part
} > "$dir/trial.lsrk"
(
    cd "$dir"
    "$kit/laser" test trial.lsrk --native-timeout-ms 1800000
    "$kit/laser" build trial.lsrk --release --symbol-prefix k_ --lean --emit-abi abi \
        --static-lib abi/libk.a --json > portable.json
)
query() {
    "$kit/laser" query entry "$dir/trial.lsrk" "$1" --symbol-prefix elm_ --json
}
writer=switch/feed.lsrm
declaration=switch/revisit.lsrm
packet=x6
if [[ $mode == x7 ]]; then
    # Change both exits and require a different register from the caller.
    writer="$dir/refill.lsrm"
    declaration="$dir/revisit.lsrm"
    awk '{print} /str x6,/ {print "\t\tmov x7,x6\n\t\tmov w6,#0"; n++}
        END {exit n!=2}' switch/feed.lsrm > "$writer"
    sed 's/packet=x6/packet=x7/' switch/revisit.lsrm > "$declaration"
    packet=x7
fi
query "$writer" > "$dir/refill.json"
sed 's/mov w8,w7/mov w8,w4/' switch/feed.lsrm > "$dir/count.lsrm"
query "$dir/count.lsrm" > "$dir/count.json"
python3 -B words.py "$dir" 5 refill
sed "s/_elm_charge/_elm_revisit/g;s/_elm_feed/_elm_refill/g;s/mov x2,x6/mov x2,$packet/" charge/control.S > "$dir/second.S"
inputs=(-std=c11 -Wall -Wextra -Werror -I. -I"$dir/abi" charge/compare.c -DVIA_REGISTER
    -DSWITCH_WRITER charge/control.S charge/upper.S "$dir/second.S" "$dir/private.S"
    "$objects"/{elm,rain,gale,gold}.o "$dir/abi/libk.a")
clang -O3 "${inputs[@]}" -o "$dir/joint"
inspect() {
    "$kit/laser" query entry "$dir/trial.lsrk" "$1" --symbol-prefix elm_ \
        --require-linked-entries "$dir/joint" --also-entry elm/fare.lsrm \
        --with-caller "$2" --proof-input --with-source --with-labels
}
inspect elm/feed.lsrm charge/reg.lsrm > "$dir/elm.lean"
inspect "$writer" "$declaration" > "$dir/fir.lean"
# Demand the old writer at the new caller. All three symbols exist.
sed 's/bl refill/bl feed/' "$declaration" > "$dir/wrong.lsrm"
if inspect elm/feed.lsrm "$dir/wrong.lsrm" > "$dir/wrong.log" 2>&1; then
    echo "accepted the wrong writer" >&2
    exit 1
fi
grep -Fq 'caller.checked linkedEntries = true' "$dir/wrong.log"
grep -Fxq 'is false' "$dir/wrong.log"
if [[ $mode == x7 ]]; then
    # Keep both call targets fixed, demand x6 on a link that moves x7.
    if inspect "$writer" switch/revisit.lsrm > "$dir/move.log" 2>&1; then
        echo "accepted the wrong move" >&2
        exit 1
    fi
    grep -Fq 'caller.checked linkedEntries = true' "$dir/move.log"
    grep -Fxq 'is false' "$dir/move.log"
fi
llvm-objdump -d --disassemble-symbols=_elm_charge,_elm_revisit,_elm_feed,_elm_refill,_elm_fare \
    "$dir/joint" > "$dir/linked.txt"
if [[ $mode != legacy ]]; then
    bash open/bind.sh "$dir" "$mode"
else
    python3 -B switch/stage.py "$dir"
    cp switch/{Joint,Hot}.lean "$dir"
    (
        cd "$dir"
        export LEAN_PATH=.
        check() {
            echo "$1"
            lean -j2 -M2400 -DwarningAsError=true -o "$1.olean" "$1.lean" > "$1.log" 2>&1 ||
                { cat "$1.log"; exit 1; }
        }
        standard='[propext, Classical.choice, Quot.sound]'
        for tag in Elm Fir; do
            for m in $(cat order); do check "$tag$m"; done
            for pair in Forward.delivery Forward.supplied Through.through Reject.rejected Client.billed Twice.revisit Twice.twice; do
                grep -Fxq "'$tag.Trail.Feed.Charge.${pair#*.}' depends on axioms: $standard" "$tag${pair%.*}.log"
            done
        done
        check Count
        check Joint
        check Hot
        grep -Fxq "'Switch.transfer' does not depend on any axioms" Joint.log
        grep -Fxq "'Switch.wrongID' depends on axioms: [propext, Quot.sound]" Joint.log
        for name in linked switched wrongCall; do
            grep -Fxq "'Switch.$name' depends on axioms: $standard" Joint.log
        done
        grep -Fxq "'Fir.Hot.wrongHot' depends on axioms: [propext, Quot.sound]" Hot.log
        grep -Fxq "'Fir.Hot.hot' depends on axioms: $standard" Hot.log
        if grep -Fq 'sorryAx' -- ./*.log; then exit 1; fi
        cat Joint.log Hot.log
    )
fi
"$dir/joint"
# Separate link, C driver instrumentation only.
clang -O1 -fsanitize=address,undefined -fno-sanitize-recover=all "${inputs[@]}" -o "$dir/san"
"$dir/san"
