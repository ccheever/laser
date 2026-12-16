set -euo pipefail
cp types.lsrk "$W/types.lsrk"
{
    head -1 owner.lsrk
    sed '/^@export_abi$/d' scale.lsrk
    sed -n '/^pub fn gp_change/,/^pub fn gp_selection/{ /^@export_abi/d; /^pub fn gp_selection/d; p; }' payload.lsrk
    sed -n '/^pub fn gp_until/,$ { /^@export_abi/d; p; }' schedule.lsrk
    tail -n +2 owner.lsrk
} | sed 's/^pub fn /fn /' >"$W/store.lsrk"
if [[ ${1:-} == prepare ]]; then exit 0; fi
"$LASER" build "$W/store.lsrk" --lean --owner GpStore --release --emit-abi "$W/store" --static-lib "$W/libstore.a" --json >"$W/store.json"
rustc --edition=2021 oracle/store.rs -L "$W" -lstatic=store -o "$W/store_test"
"$W/store_test" >"$W/owner-count"
