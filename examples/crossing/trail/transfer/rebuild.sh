#!/bin/bash
# @ref LLP 0046.048#trail-outcome-under-the-freeze — after disclosure only.
set -euo pipefail
cd "$(dirname "$0")/.."
kit=$(cd "$1" && pwd)
dir=$(cd "$2" && pwd)
export LASER_LEAN_CHECK="$kit/laser-lean-check"
mkdir "$dir/pack"
for name in feed fare; do
    if "$kit/laser" query entry elm/trail.lsrk "transfer/$name.lsrm" --symbol-prefix gold_ \
        --require-linked-entries "$dir/linked/first0" --json > "$dir/original-$name" 2>&1; then
        echo "unexpected exact reproduction of $name" >&2
        exit 1
    fi
    "$kit/laser" query entry elm/trail.lsrk "transfer/adjust-$name.lsrm" --symbol-prefix elm_ \
        --json > "$dir/pack/$name.json"
done
grep -F 'unsupported entry word 0xd342fc84' "$dir/original-feed"
grep -F 'unsupported instruction or operands for movi' "$dir/original-fare"
python3 -B words.py "$dir/pack" 4
clang -c "$dir/pack/private.S" -o "$dir/adjust.o"
rivals=("$dir/rain.o" "$dir/gale.o" "$dir/gold.o")
for mode in portable adjust; do
    python3 -B trial.py "$dir/$mode" build "$dir/$mode.o" "${rivals[@]}"
done
clang -std=c11 -O3 -mcpu=native upper.c upper.S "$dir/adjust.o" "${rivals[@]}" -o "$dir/adjust-upper"
"$dir/adjust-upper"
for exe in first0 first1 last0 last1; do
    "$kit/laser" query entry elm/trail.lsrk transfer/adjust-feed.lsrm \
        --also-entry transfer/adjust-fare.lsrm --symbol-prefix elm_ \
        --require-linked-entries "$dir/adjust/$exe" --proof-input --with-source --with-labels \
        > "$dir/adjust/$exe.lean"
done
