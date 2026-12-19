#!/bin/bash
# @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
# Replay after the frozen trial. The inspected binaries are never run here.
set -euo pipefail
cd "$(dirname "$0")"
kit=$(cd "$1" && pwd)
out=$(cd "$2" && pwd)
export LASER_LEAN_CHECK="$kit/laser-lean-check" ELAN_TOOLCHAIN=leanprover/lean4:v4.36.0
shared=(ArmBlock Frame Names Effects Nested ArmEdit Path Trace Wide Delivery Rank RankTests Relate Distance ReadStep)
client=(FareSource Fare FeedSource FeedEntry FeedRelation FeedResult FeedMachine Feed Receipt Transfer TransferTests Trail ClientTests)
for image in first0 first1 last0 last1; do
    dir="$out/$image-ranked"
    mkdir "$dir"
    "$kit/laser" query entry elm/trail.lsrk elm/feed.lsrm --symbol-prefix elm_ \
        --require-linked-entries "$out/$image" --proof-input --with-source --with-labels \
        --also-entry elm/fare.lsrm > "$dir/Image.lean"
    cmp "$out/$image-proof/Image.lean" "$dir/Image.lean"
    cp elm/Facts.lean "$dir"
    for m in "${shared[@]}"; do cp "../entry/$m.lean" "$dir"; done
    for m in "${client[@]}"; do cp "proof/$m.lean" "$dir"; done
    (
        cd "$dir"
        export LEAN_PATH=.
        for m in Image "${shared[@]}" Facts "${client[@]}"; do
            lean -j2 -M2400 -DwarningAsError=true -o "$m.olean" "$m.lean" > "$m.log" 2>&1 ||
                { cat "$m.log"; exit 1; }
        done
        cat Trail.log ClientTests.log
        grep -Fxq "'Trail.Feed.Tests.receipt27' depends on axioms: [propext, Classical.choice, Quot.sound]" ClientTests.log
        grep -Fxq "'Trail.Feed.Tests.noStutter' depends on axioms: [propext, Classical.choice, Quot.sound]" TransferTests.log
        for thm in pair feedInvalid fareInvalid; do
            grep -Fxq "'Trail.Feed.$thm' depends on axioms: [propext, Classical.choice, Quot.sound]" Trail.log
        done
        echo "$image checked"
    )
done
