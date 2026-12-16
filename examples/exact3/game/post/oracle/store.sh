set -euo pipefail
sed '/^@export_abi$/d' types.lsrk scale.lsrk owner.lsrk >"$W/store.lsrk"
"$LASER" build "$W/store.lsrk" --lean --owner GpStore --release --emit-abi "$W/store" --static-lib "$W/libstore.a" --json >"$W/store.json"
rustc --edition=2021 oracle/store.rs -L "$W" -lstatic=store -o "$W/store_test"
"$W/store_test" >"$W/owner-count"
