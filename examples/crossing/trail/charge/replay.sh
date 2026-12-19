#!/bin/bash
# @ref LLP 0049.019.007#trail-caller — private development replay.
set -euo pipefail
kit=$(cd "$1" && pwd)
objects=$(cd "$2" && pwd)
case "$3" in cell|reg|clear-cell|clear-reg) ;; *) exit 2 ;; esac
route=${3#clear-}
case "$route" in
    reg)  other=cell; via=true; flag=-DVIA_REGISTER ;;
    cell) other=reg;  via=false; flag=-UVIA_REGISTER ;;
esac
cd "$(dirname "$0")/.."
export LASER_LEAN_CHECK="$kit/laser-lean-check" ELAN_TOOLCHAIN=leanprover/lean4:v4.36.0
dir="$objects/charge-$3"
mkdir "$dir"
cat elm/trail.lsrk charge/charge.part > "$dir/trial.lsrk"
"$kit/laser" test "$dir/trial.lsrk" --native-timeout-ms 1800000
(
    cd "$dir"
    "$kit/laser" build trial.lsrk --release --symbol-prefix k_ --lean --emit-abi abi \
        --static-lib abi/libk.a --json > portable.json
)

writer=elm/feed.lsrm
pair="$objects/elm.o"
if [[ $3 == clear-* ]]; then
    # Change only the writer's error exit, after the correct publication.
    writer="$dir/feed.lsrm"
    awk '/^  invalid:/ {bad=1} {print} bad && /str x6,/ {print "    mov w6, #0"; n++}
         END {exit n!=1}' elm/feed.lsrm > "$writer"
    "$kit/laser" query entry "$dir/trial.lsrk" "$writer" --symbol-prefix elm_ --json > "$dir/feed.json"
    "$kit/laser" query entry "$dir/trial.lsrk" elm/fare.lsrm --symbol-prefix elm_ --json > "$dir/fare.json"
    python3 -B words.py "$dir" 5
    pair="$dir/elm.o"
    clang -c "$dir/private.S" -o "$pair"
fi

# Clang supplies the relocation control. The actual words at the
# linked symbol must match the independent machine K declaration.
inputs=(-std=c11 -Wall -Wextra -Werror -I. -I"$dir/abi" charge/compare.c "$flag"
    charge/control.S charge/upper.S "$pair" "$objects"/{rain,gale,gold}.o "$dir/abi/libk.a")
clang -O3 "${inputs[@]}" -o "$dir/joint"
inspect() {
    "$kit/laser" query entry "$dir/trial.lsrk" "$writer" --symbol-prefix elm_ \
        --require-linked-entries "$dir/joint" --also-entry elm/fare.lsrm \
        --with-caller "charge/$1.lsrm" --proof-input --with-source --with-labels
}
inspect "$route" > "$dir/Image.lean"
if inspect "$other" > "$dir/mismatch.log" 2>&1; then
    echo "accepted a different caller" >&2
    exit 1
fi
grep -Fq 'caller.checked linkedEntries = true' "$dir/mismatch.log"

shared=(ArmBlock Frame Names Effects Nested ArmEdit Path Trace Wide Delivery Rank Relate Distance ReadStep Calls Legs Carry)
leaves=(FareSource Fare FeedSource FeedEntry FeedRelation FeedResult FeedMachine Feed Receipt Transfer Trail TransferTests ClientTests)
caller=(Again Forward BridgeCalls Through Reject Client Twice)
if [[ $3 == clear-reg ]]; then caller=(Refusal); fi
cp elm/Facts.lean "$dir"
for m in "${shared[@]}"; do cp "../entry/$m.lean" "$dir"; done
for m in "${leaves[@]}"; do cp "proof/$m.lean" "$dir"; done
for m in "${caller[@]}"; do cp "charge/$m.lean" "$dir"; done
echo "def fromRegister := $via" > "$dir/Request.lean"
(
    cd "$dir"
    export LEAN_PATH=.
    for m in Image "${shared[@]}" Facts "${leaves[@]}" Request "${caller[@]}"; do
        echo "$3 $m"
        lean -j2 -M2400 -DwarningAsError=true -o "$m.olean" "$m.lean" > "$m.log" 2>&1 ||
            { cat "$m.log"; exit 1; }
    done
    if [[ $3 == clear-reg ]]; then
        grep -Fxq "'Trail.Refusal.wrongReturn' depends on axioms: [propext]" Refusal.log
        cp "$OLDPWD/charge/Forward.lean" .
        if lean -j2 -M2400 -DwarningAsError=true Forward.lean > Forward.log 2>&1; then
            echo "accepted a lost return register" >&2
            exit 1
        fi
        grep -Fq '0 = W x' Forward.log
        exit 0
    fi
    cat Again.log Forward.log BridgeCalls.log Through.log Reject.log Client.log Twice.log > axioms
    for name in delivery supplied bridge through rejected billed twice; do
        grep -Fxq "'Trail.Feed.Charge.$name' depends on axioms: [propext, Classical.choice, Quot.sound]" axioms
    done
    for name in reuse wrongHalf otherChannel; do
        grep -Fxq "'Trail.Feed.Charge.$name' depends on axioms: [propext]" axioms
    done
)
if [[ $3 == clear-reg ]]; then echo "refused before execution"; exit 0; fi
"$dir/joint"
# Only the C driver is instrumented. This is a different link.
clang -O1 -fsanitize=address,undefined -fno-sanitize-recover=all "${inputs[@]}" -o "$dir/san"
"$dir/san"
