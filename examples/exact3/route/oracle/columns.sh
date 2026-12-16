# Run with no arguments for the normal cross-module and differential check.
set -euo pipefail
if [[ $# -gt 0 ]]; then
    export ROUTE_WORK="$(mktemp -d "$CARGO_TARGET_DIR/route-column-mutant.XXXXXX")"
    trap 'python3 -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$ROUTE_WORK"' EXIT
else
    export ROUTE_WORK="${ROUTE_WORK:-$CARGO_TARGET_DIR/route-check}/columns"
fi
source "$(dirname "$0")/env.sh"
bash shared/join_columns.sh
cp oracle/{columns_test,settled_test}.lsrk "$S/"
if [[ ${1:-} == reader ]]; then
    (cd "$S" && "$LASER" test columns_test.lsrk)
    exit 0
fi
flags=(--release --lean)
if [[ ${1:-} == provider ]]; then flags=(--dev --force-all-checks); fi
"$LASER" build "$S/route.lsrk" --target=native64 "${flags[@]}" --emit-abi "$S/native" > "$S/provider.log"
"$CC" -O0 -ffp-contract=off -fPIC -shared "$S/native/route.c" -o "$S/columns.so"
python3 oracle/columns.py
if [[ ${1:-} == provider ]]; then exit 0; fi
(
    cd "$S"
    for module in columns route; do
        "$LASER" verify "$module.lsrk" --lean > "$module.verify"
        grep 'LEAN CHECKED' "$module.verify"
    done
    "$LASER" test columns_test.lsrk
    "$LASER" test settled_test.lsrk
)
