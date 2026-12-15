# Run in the copy made by kmutate. Do not use the original source tree.
set -euo pipefail
export ROUTE_WORK="$(mktemp -d "$CARGO_TARGET_DIR/route-mutant.XXXXXX")"
trap 'rm -rf "$ROUTE_WORK"' EXIT
source oracle/join.sh
cat tests.lsrk >> "$S/route.lsrk"
"$LASER" build "$S/route.lsrk" --dev --lean --target=native64 --force-all-checks --emit-abi "$S/abi" > "$S/build.log"
"$CC" -O0 -ffp-contract=off -I"$S/abi" "$S/abi/route.c" oracle/forced.c -DPRIVATE_TESTS -o "$S/check"
python3 oracle/km.py
