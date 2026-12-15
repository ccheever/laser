source /Users/ccheever/k-port/lanes/route/lane-env.sh
source oracle/env.sh
: > "$S/route.lsrk"
for name in geometry values codec location table index chain router project runner api tests; do
    if test -f "$name.lsrk"; then cat "$name.lsrk" >> "$S/route.lsrk"; fi
done
