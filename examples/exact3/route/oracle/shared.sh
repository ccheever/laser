source "$(dirname "$0")/env.sh"
export ROUTE_WORK="$S/shared"
bash shared/join.sh
cp oracle/shared_import.lsrk "$ROUTE_WORK/"
cat "$ROUTE_WORK/route.lsrk" oracle/shared_builder.lsrk > "$ROUTE_WORK/builder.lsrk"
(
    cd "$ROUTE_WORK"
    "$LASER" verify route.lsrk --lean > verify.txt
    grep 'LEAN CHECKED' verify.txt
    "$LASER" test shared_import.lsrk
    "$LASER" test builder.lsrk
)
if [[ ${1:-} == --verified ]]; then
    cat oracle/sweeps/shared.txt
else
    python3 oracle/shared_mutate.py
fi
