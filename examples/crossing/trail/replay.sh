#!/bin/bash
# @ref LLP 0046.048#trail-rehearsal — exact pair and concrete examples only.
set -euo pipefail
cd "$(dirname "$0")"
kit=$(cd "$1" && pwd)
out=$(cd "$2" && pwd)
export LASER_LEAN_CHECK="$kit/laser-lean-check" ELAN_TOOLCHAIN=leanprover/lean4:v4.36.0
for image in first0 first1 last0 last1; do
    dir="$out/$image-proof"
    mkdir "$dir"
    "$kit/laser" query entry elm/trail.lsrk elm/feed.lsrm --symbol-prefix elm_ \
        --require-linked-entries "$out/$image" --proof-input --with-source --with-labels \
        --also-entry elm/fare.lsrm > "$dir/Image.lean"
    if "$kit/laser" query entry elm/trail.lsrk elm/wrong-feed.lsrm --symbol-prefix elm_ \
        --require-linked-entries "$out/$image" --json > "$dir/wrong" 2>&1; then
        echo "unexpected wrong linked body" >&2
        exit 1
    fi
    grep -F 'linked _elm_feed differs at word 18' "$dir/wrong"
    cp elm/Facts.lean "$dir"
    for m in ArmBlock Frame Names Effects Nested ArmEdit Path Trace Wide Delivery; do
        cp "$kit/examples/crossing/entry/$m.lean" "$dir"
    done
    (
        cd "$dir"
        export LEAN_PATH=.
        for m in ArmBlock Frame Image Names Effects Nested ArmEdit Path Trace Wide Delivery Facts; do
            lean -j2 -M 2300 -DwarningAsError=true -o "$m.olean" "$m.lean"
        done
        echo "$image checked"
    )
done
