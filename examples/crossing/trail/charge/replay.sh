#!/bin/bash
# @ref LLP 0049.019.007#trail-caller — private development replay.
set -euo pipefail
kit=$(cd "$1" && pwd)
objects=$(cd "$2" && pwd)
# @ref LLP 0049.017.011#the-experiment-i-stand-behind
case "$3" in
    cell|reg|next|copy-cell|copy-reg|copy-next|clear-cell|clear-reg|lost-cell|lost-reg|upper-reg|one-cell) ;;
    *) exit 2 ;;
esac
route=${3##*-}
case "$route" in
    reg)  other=cell; flag=-DVIA_REGISTER ;;
    cell) other=reg; flag=-UVIA_REGISTER ;;
    next) other=reg; flag=-DVIA_REGISTER ;;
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
if [[ $3 == *-* ]]; then
    # Change the provider only after the correct publication.
    writer="$dir/feed.lsrm"
    awk -v mode="${3%-*}" '
        /clobber/ && mode=="lost" {sub("x4,","x4, x5,")}
        /^  invalid:/ {bad=1}
        {print}
        /str x6,/ && (bad || mode=="copy") {
            if (mode=="copy") print "    mov x7, x6"
            if (mode=="upper") print "    mov w6, w6"
            else if (mode=="lost") print "    mov w5, #0"
            else if (mode=="one") print "    mov w6, #1"
            else print "    mov w6, #0"
            n++
        }
        END {exit n!=(mode=="copy"?2:1)}' elm/feed.lsrm > "$writer"
    "$kit/laser" query entry "$dir/trial.lsrk" "$writer" --symbol-prefix elm_ --json > "$dir/feed.json"
    "$kit/laser" query entry "$dir/trial.lsrk" elm/fare.lsrm --symbol-prefix elm_ --json > "$dir/fare.json"
    python3 -B words.py "$dir" 5
    pair="$dir/elm.o"
    clang -c "$dir/private.S" -o "$pair"
fi

# Clang supplies the relocation control. The actual words at the
# linked symbol must match the independent machine K declaration.
control=charge/control.S
declaration="charge/$route.lsrm"
if [[ $route == next ]]; then
    control="$dir/control.S"
    declaration="$dir/next.lsrm"
    sed 's/packet=x6/packet=x7/' charge/reg.lsrm > "$declaration"
    sed 's/mov x2,x6/mov x2,x7/' charge/control.S > "$control"
fi
inputs=(-std=c11 -Wall -Wextra -Werror -I. -I"$dir/abi" charge/compare.c "$flag"
    "$control" charge/upper.S "$pair" "$objects"/{rain,gale,gold}.o "$dir/abi/libk.a")
clang -O3 "${inputs[@]}" -o "$dir/joint"
inspect() {
    "$kit/laser" query entry "$dir/trial.lsrk" "$writer" --symbol-prefix elm_ \
        --require-linked-entries "$dir/joint" --also-entry elm/fare.lsrm \
        --with-caller "$1" --proof-input --with-source --with-labels
}
inspect "$declaration" > "$dir/Image.lean"
if inspect "charge/$other.lsrm" > "$dir/mismatch.log" 2>&1; then
    echo "accepted a different caller" >&2
    exit 1
fi
grep -Fq 'caller.checked linkedEntries = true' "$dir/mismatch.log"

shared=(ArmBlock Frame Names Effects Nested ArmEdit Path Trace Wide Delivery Rank Relate Distance ReadStep Calls Legs Carry)
leaves=(FareSource Fare FeedSource FeedEntry FeedRelation FeedResult FeedMachine Feed Receipt Transfer Trail TransferTests ClientTests)
reject=
caller=(Ground Again BridgeCalls Forward Through Reject Client Twice)
case "$3" in
    clear-reg) caller=(Refusal NoExit Guards); reject=delivery ;;
    next|copy-reg) caller=(Ground Crossed NoExit); reject=delivery ;;
    lost-*) caller=(Lost); reject=supplied ;;
    one-cell) caller+=(One) ;;
    upper-reg) caller+=(Upper) ;;
esac
cp elm/Facts.lean "$dir"
for m in "${shared[@]}"; do cp "../entry/$m.lean" "$dir"; done
for m in "${leaves[@]}"; do cp "proof/$m.lean" "$dir"; done
for m in "${caller[@]}"; do cp "charge/$m.lean" "$dir"; done
cp charge/Transport.lean "$dir"
cp "charge/routes/$route.lean" "$dir/Request.lean"
(
    cd "$dir"
    export LEAN_PATH=.
    for m in Image "${shared[@]}" Facts "${leaves[@]}" Transport Request "${caller[@]}"; do
        echo "$3 $m"
        lean -j2 -M2400 -DwarningAsError=true -o "$m.olean" "$m.lean" > "$m.log" 2>&1 ||
            { cat "$m.log"; exit 1; }
    done
    if grep -Fq 'sorryAx' -- ./*.log; then exit 1; fi
    basic='[propext]'
    std='[propext, Classical.choice, Quot.sound]'
    require_proof() {
        grep -Fxq "'Trail.Feed.Charge.$1' depends on axioms: $2" "$3.log"
    }
    if [[ -f Ground.log ]]; then
        require_proof noConstant "$std" Ground
        require_proof constantFails "$basic" Ground
        require_proof wrongBase "$basic" Ground
    fi
    case "$3" in
        clear-reg)
            grep -Fxq "'Trail.Refusal.wrongReturn' depends on axioms: [propext]" Refusal.log
            grep -Fxq "'Trail.Feed.Charge.guardEdges' does not depend on any axioms" Guards.log
            require_proof exitEvidence "$std" Guards
            require_proof zeroIsAmbiguous "$basic" Guards
            require_proof consumedEmpty "$basic" Guards ;;
        one-cell) require_proof nonzeroReject "$basic" One ;;
        upper-reg) require_proof changedHigh "$basic" Upper ;;
        next|copy-reg) require_proof crossed "$basic" Crossed ;;
    esac
    if [[ -n $reject ]]; then
        # Require a kernel proof of impossibility, plus a successful
        # proof for the other obligation in this exact image.
        if [[ $reject == delivery ]]; then
            require_proof noDelivery "$std" NoExit
            unaffected=supplied
        else
            require_proof noSlot "$basic" Lost
            unaffected=delivery
        fi
        cp "$OLDPWD/charge/Forward.lean" .
        if lean -j2 -M2400 -DwarningAsError=true Forward.lean > Forward.log 2>&1; then
            echo "accepted a broken handoff" >&2
            exit 1
        fi
        require_proof "$unaffected" "$std" Forward
        echo "refused $reject"
        exit 0
    fi
    require_proof delivery "$std" Forward
    require_proof supplied "$std" Forward
    require_proof bridge "$std" BridgeCalls
    require_proof through "$std" Through
    require_proof rejected "$std" Reject
    require_proof billed "$std" Client
    require_proof twice "$std" Twice
    require_proof reuse "$basic" Again
    require_proof wrongHalf "$basic" Client
    require_proof otherChannel "$basic" Client
)
if [[ -n $reject ]]; then echo "refused before execution"; exit 0; fi
"$dir/joint"
# Only the C driver is instrumented. This is a different link.
clang -O1 -fsanitize=address,undefined -fno-sanitize-recover=all "${inputs[@]}" -o "$dir/san"
"$dir/san"
