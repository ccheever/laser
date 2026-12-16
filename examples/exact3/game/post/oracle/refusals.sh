set -euo pipefail
cat "$W/post.lsrk" oracle/refusals.lsrk oracle/audit/dirty.lsrk >"$W/refuse.lsrk"
"$LASER" test "$W/refuse.lsrk" --native-timeout-ms 3600000 --json >"$W/refuse.json"
sed -e 's/if result!=0: return result/if result==0: return result/' -e 's/modes.len>8/modes.len>9/' -e 's/if mode>3 or/if mode>4 or/' \
    -e 's/dst.len<10 or source>2/dst.len<10 or source>3/' -e 's/slot.len<4 or kind>4/slot.len<4 or kind>5/' \
    "$W/refuse.lsrk" >"$W/unsafe-capacity.lsrk"
if "$LASER" test "$W/unsafe-capacity.lsrk" --native-timeout-ms 3600000 --json >"$W/unsafe-capacity.json"; then exit 1; fi
