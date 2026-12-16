source "$(dirname "$0")/env.sh"
cat "$S/route.lsrk" shared/route_table.lsrk oracle/guards.lsrk > "$S/guards.lsrk"
"$LASER" test "$S/guards.lsrk"
