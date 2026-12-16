#!/bin/bash
# R11: each shared reader against Rust on generated inputs (oracle/fuzz.rs),
# a million per entry point unless GDS_FUZZ_N says otherwise. S holds
# gd.lsrk, vectors.txt and the harvested Rust fixtures (oracle/vectors.sh).
set -euo pipefail
cd "$(dirname "$0")/../.."
: "${S:?}" "${LASER:?}" "${RUST_TREE:?}"
F="$S/shared-fuzz"
mkdir -p "$F"
SHARED_OUT="$F" SHARED_HARNESS=1 python3 shared/oracle/replay.py > "$F/replay.log"
(cd "$F" && "$LASER" build harness.lsrk --target=native64 --release --emit-abi abi > build.log)
for c in "$F"/abi/*.c; do clang -std=c11 -O2 -ffp-contract=off -c "$c" -o "${c%.c}.o"; done
"${AR:-ar}" rcs "$F/libgdsfuzz.a" "$F"/abi/*.o
here=$PWD
cd "$RUST_TREE/game"
python3 "$here/oracle/artifacts.py" debug exact-game-data exact-game-core > "$F/args"
paths=()
while IFS= read -r flag; do paths+=("$flag"); done < "$F/args"
GDS_ABI="$F/abi" rustc --edition=2021 -Copt-level=2 -Cdebug-assertions=yes -Coverflow-checks=yes --cfg gds_fuzz \
  "${paths[@]}" "$here/oracle/vectors.rs" -L "native=$F" -l static=gdsfuzz -o "$F/fuzz"
"$F/fuzz" | tee "$S/shared-fuzz.log"
# Control: with each row's last byte flipped, every row must differ.
if GDS_FUZZ_CONTROL=1 GDS_FUZZ_N=2000 "$F/fuzz" > "$F/control.log" 2> /dev/null; then
  echo "fuzz control passed: the comparison does not consult K"; exit 1
fi
python3 - "$F/control.log" <<'PY'
import re, sys
rows = re.findall(r'^fuzz (\w+) (\d+) compared, (\d+) differ$', open(sys.argv[1]).read(), re.M)
assert len(rows) == 5 and all(a == b for _, a, b in rows), rows
print('fuzz control: every flipped row differs in', len(rows), 'families')
PY
