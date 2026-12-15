source "$LANE_ROOT/lane-env.sh"
source oracle/env.sh
# Only scalar and validate are needed. Keep the Unicode case data out of the join.
sed -n '/^pub fn base_scalar(/,/^\/\/ Case data/{ /^\/\/ Case data/d; /^@export_abi/d; s/^pub fn /fn /; p; }' vendor/base/text.lsrk | expand -t 2 > "$S/route.lsrk"
grep -q '^fn base_validate(' "$S/route.lsrk"
for name in geometry values codec vendor/location/store vendor/location/url location table index chain router project runner api; do
    cat "$name.lsrk" >> "$S/route.lsrk"
done
