source "$LANE_ROOT/lane-env.sh"
source oracle/env.sh
: > "$S/route.lsrk"
for name in geometry values codec vendor/location/store vendor/location/url location table index chain router project runner api; do
    cat "$name.lsrk" >> "$S/route.lsrk"
done
