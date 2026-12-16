# kmutate invokes each stage in the mutated copy. Never join the original.
set -euo pipefail
export ROUTE_WORK="$(mktemp -d "$CARGO_TARGET_DIR/route-mutant.XXXXXX")"
trap 'python3 -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$ROUTE_WORK"' EXIT
source oracle/join.sh
flags=()
if [[ ${1:-} == shared ]]; then
    cat shared/route_table.lsrk oracle/shared_builder.lsrk >> "$S/route.lsrk"
    sed '/^from /d' oracle/shared_import.lsrk >> "$S/route.lsrk"
    flags+=(-DSHARED_TESTS)
fi
if [[ ${2:-} == full ]]; then
    cat tests.lsrk >> "$S/route.lsrk"
    flags+=(-DPRIVATE_TESTS)
else
    flags+=(-DFAST)
fi
"$LASER" build "$S/route.lsrk" --dev --target=native64 --force-all-checks --emit-abi "$S/abi" > "$S/build.log"
"$CC" -O0 -ffp-contract=off -I"$S/abi" "$S/abi/route.c" oracle/forced.c "${flags[@]}" -o "$S/check"
if [[ ${1:-} == shared && ${2:-} != full ]]; then
    "$S/check"
else
    python3 oracle/km.py
fi
