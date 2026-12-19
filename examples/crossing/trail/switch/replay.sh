#!/bin/bash
# @ref LLP 0049.017.011#provider-substitution
set -euo pipefail
kit=$(cd "$1" && pwd)
objects=$(cd "$2" && pwd)
cd "$(dirname "$0")/.."
export LASER_LEAN_CHECK="$kit/laser-lean-check" ELAN_TOOLCHAIN=leanprover/lean4:v4.36.0
dir="$objects/switch"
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
query switch/feed.lsrm > "$dir/refill.json"
sed 's/mov w8,w7/mov w8,w4/' switch/feed.lsrm > "$dir/count.lsrm"
query "$dir/count.lsrm" > "$dir/count.json"
python3 -B words.py "$dir" 5 refill
sed 's/_elm_charge/_elm_revisit/g;s/_elm_feed/_elm_refill/g' charge/control.S > "$dir/second.S"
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
inspect switch/feed.lsrm switch/revisit.lsrm > "$dir/fir.lean"
# Demand the old writer at the new caller. All three symbols exist.
sed 's/bl refill/bl feed/' switch/revisit.lsrm > "$dir/wrong.lsrm"
if inspect elm/feed.lsrm "$dir/wrong.lsrm" > "$dir/wrong.log" 2>&1; then
    echo "accepted the wrong writer" >&2
    exit 1
fi
grep -Fq 'caller.checked linkedEntries = true' "$dir/wrong.log"
grep -Fxq 'is false' "$dir/wrong.log"
llvm-objdump -d --disassemble-symbols=_elm_charge,_elm_revisit,_elm_feed,_elm_refill,_elm_fare \
    "$dir/joint" > "$dir/linked.txt"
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
"$dir/joint"
# Separate link, C driver instrumentation only.
clang -O1 -fsanitize=address,undefined -fno-sanitize-recover=all "${inputs[@]}" -o "$dir/san"
"$dir/san"
