source /Users/ccheever/k-port/lanes/route/lane-env.sh
source oracle/env.sh
: > "$S/route.lsrk"
for name in geometry values codec vendor/location/store vendor/location/url location table index chain router project runner api; do
    if test -f "$name.lsrk"; then cat "$name.lsrk" >> "$S/route.lsrk"; fi
done
