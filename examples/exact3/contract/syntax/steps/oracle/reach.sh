#!/usr/bin/env bash
# Run after check.sh using its printed output directory. This second
# native comparison never replaces the K library used by the Cargo tests.
set -euo pipefail
dir=$(cd "$(dirname "$0")/.." && pwd)
cd "$1"
run=$PWD
here=$(mktemp -d "$run/reach.XXXXXXXX")
cd "$here"
ln -s "$run/abi" abi
ln -s "$run/work" work
ln -s "$run/observed" observed
deps=()
while IFS= read -r -d '' arg; do deps+=("$arg"); done < "$run/cargo.args"
python3 "$dir/oracle/reach.py"
cc -std=c11 -ffp-contract=off -O0 -I abi -c reach.c -o reach.o
ar rcs libsteps.a reach.o
rustc --edition 2024 --crate-name steps_ffi --crate-type rlib abi/joined.rs -O -L "$here" -l static=steps -o libsteps_ffi.rlib
source "$dir/oracle/adapter/compile.sh"
for table in cases.bin extra/cases.bin inputs.bin; do
    ./compare "$run/$table" > answers.out 2>>reach.log
    case "$table" in
        inputs.bin) cmp answers.out "$run/stock.out" ;;
        *) cmp answers.out "$(dirname "$run/$table")/expected.out" ;;
    esac
done
cp "$run/lines.txt" .
rustc --edition 2024 -O -C panic=abort "$dir/oracle/generate.rs" "${deps[@]}" "${link[@]}" --extern "adapted=$here/libadapted.rlib" -o sample
./sample 1000 2>>reach.log
python3 "$dir/oracle/reach.py" check
