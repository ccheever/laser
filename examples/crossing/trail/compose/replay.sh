#!/bin/bash
# @ref LLP 0049.017.011#checking-the-k-caller
# Reuse the compiled core and provider proofs of open/replay.sh.
set -euo pipefail
kit=$(cd "$1" && pwd)
objects=$(cd "$2" && pwd)
cd "$(dirname "$0")/.."
export LASER_LEAN_CHECK="$kit/laser-lean-check" ELAN_TOOLCHAIN=leanprover/lean4:v4.36.0
entry=$(cd ../../../crates/laser-cli/src/prove_asm/entry && pwd)
imports="$PWD/compose/imports.py"
base="$objects/open"
out="$objects/settle"
mkdir "$out" "$out/shared"
ln -s "$base/core" "$out/core"
cmp "$base/x6/trial.lsrk" "$base/x7/trial.lsrk"
cat "$base/x7/trial.lsrk" compose/settle.part > "$out/trial.lsrk"
(
    cd "$out"
    "$kit/laser" test trial.lsrk --native-timeout-ms 1800000
    "$kit/laser" build trial.lsrk --release --symbol-prefix k_ --lean --emit-abi abi \
        --static-lib abi/libk.a --json > portable.json
    "$kit/laser" query entry trial.lsrk --compose settle --providers feed,fare,refill \
        --proof-input > terms
    shasum -a 256 trial.lsrk terms "$kit/laser" | sed 's@  .*/laser$@  laser@'
)
{ echo "import Image"; cat "$entry/compose.lean"; } > "$out/shared/Compose.lean"
{ echo "import Compose"; cat "$out/terms"; } > "$out/shared/Export.lean"
cp compose/{Connect,SourceCall,Use}.lean "$out/shared"
check() {
    lean -j2 -M2400 -DwarningAsError=true -o "$1.olean" "$1.lean" > "$1.log" 2>&1 ||
        { cat "$1.log"; exit 1; }
    if grep -Fq 'sorryAx' "$1.log"; then exit 1; fi
    python3 -B "$imports" "$@"
    cat "$1.log"
}
(
    cd "$out/shared"
    export LEAN_PATH=.:../core
    check Compose ../core/Image
    check Export Compose
    check Connect Export ../core/Application
    check SourceCall Connect
    check Use SourceCall ../core/Sample
    shasum -a 256 *.olean > ../shared.sum
    mv ./*.lean ..
)
check_client() {
    mkdir "$1"
    cp compose/ImageCheck.lean "$1"
    (
        cd "$1"
        export LEAN_PATH=.:../shared:../core:"$2"
        check ImageCheck ../shared/Use "$2/Bound"
        for theorem in composed refusal; do
            grep -Fxq "'Settle.$theorem' depends on axioms: [propext, Classical.choice, Quot.sound]" ImageCheck.log
        done
    )
}
python3 -B compose/controls.py "$kit/laser" "$out" "$entry"
for route in x6 x7; do
    echo "Original bindings for $route"
    original="$base/$route"
    check_client "$out/old-$route" "$original"
    echo "New native comparison link for $route"
    dir="$out/$route"
    mkdir "$dir"
    inputs=(-std=c11 -Wall -Wextra -Werror -I. -I"$out/abi" charge/compare.c -DVIA_REGISTER
        -DSWITCH_WRITER -DCHECK_SETTLE charge/control.S charge/upper.S "$original/second.S"
        "$original/private.S" "$objects"/{elm,rain,gale,gold}.o "$out/abi/libk.a")
    clang -O3 "${inputs[@]}" -o "$dir/joint"
    inspect() {
        "$kit/laser" query entry "$out/trial.lsrk" "$1" --symbol-prefix elm_ \
            --require-linked-entries "$dir/joint" --also-entry elm/fare.lsrm \
            --with-caller "$2" --proof-input --with-source --with-labels
    }
    inspect elm/feed.lsrm charge/reg.lsrm > "$dir/elm.lean"
    if [[ $route == x6 ]]; then
        inspect switch/feed.lsrm switch/revisit.lsrm > "$dir/fir.lean"
    else
        inspect "$original/refill.lsrm" "$original/revisit.lsrm" > "$dir/fir.lean"
    fi
    llvm-objdump -d --disassemble-symbols=_elm_charge,_elm_revisit,_elm_feed,_elm_refill,_elm_fare \
        "$dir/joint" > "$dir/linked.txt"
    bash open/bind.sh "$dir" "$route"
    check_client "$out/new-$route" "$dir"
    "$dir/joint"
    clang -O1 -fsanitize=address,undefined -fno-sanitize-recover=all "${inputs[@]}" -o "$dir/san"
    "$dir/san"
    (cd "$base/core"; shasum -a 256 -c ../compiled > "$dir/reused")
    (cd "$out/shared"; shasum -a 256 -c ../shared.sum >> "$dir/reused")
    echo "Shared artifacts checked after $route"
done
