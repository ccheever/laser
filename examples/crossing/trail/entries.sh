#!/bin/bash
# @ref LLP 0046.048#trail-rehearsal — reproduce the private comparison.
set -euo pipefail
cd "$(dirname "$0")"
kit=$(cd "$1" && pwd)
dir=$(cd "$2" && pwd)
export LASER_LEAN_CHECK="$kit/laser-lean-check"
test ! -e "$dir/linked"
for name in rain gale; do
    rustc +1.99.1 "rust/$name.rs" --edition=2021 -Copt-level=3 -Ctarget-cpu=native \
        -Cpanic=abort --emit="obj=$dir/$name.o"
done
clang -O3 -mcpu=native -c gold/gold.S -o "$dir/gold.o"
"$kit/laser" build elm/trail.lsrk --release --symbol-prefix elm_ --emit-abi "$dir/lib" \
    --static-lib "$dir/lib/libelm.a" --json > "$dir/portable.json"
llvm-ar p "$dir/lib/libelm.a" > "$dir/portable.o"
for name in feed fare; do
    "$kit/laser" query entry elm/trail.lsrk "elm/$name.lsrm" --symbol-prefix elm_ --json \
        > "$dir/$name.json"
done
# Only labels, alignment and the unmodified inspection words. No proof or selection.
python3 -B words.py "$dir" 5
clang -c "$dir/private.S" -o "$dir/elm.o"
rivals=("$dir/rain.o" "$dir/gale.o" "$dir/gold.o")
python3 -B trial.py "$dir/linked" build "$dir/elm.o" "${rivals[@]}"
clang -std=c11 -O3 -mcpu=native check.c time.c "$dir/portable.o" "${rivals[@]}" -o "$dir/test"
"$dir/test"
for name in portable elm; do
    clang -std=c11 -O3 -mcpu=native upper.c upper.S "$dir/$name.o" "${rivals[@]}" -o "$dir/$name-upper"
    "$dir/$name-upper"
done
if "$kit/laser" build elm/trail.lsrk --release --prove-asm --machine-entry elm/feed.lsrm \
    --symbol-prefix elm_ --emit-abi "$dir/selected" --static-lib "$dir/selected/libelm.a" \
    --json > "$dir/selection" 2>&1; then
    echo "unexpected ordinary selection" >&2
    exit 1
fi
grep -F 'invalid register nzcv' "$dir/selection"
