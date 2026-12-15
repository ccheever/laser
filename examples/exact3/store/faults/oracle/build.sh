source "$LANE_ROOT/lane-env.sh"
set -eu
cat masks.lsrk generated.lsrk types.lsrk disk.lsrk paths.lsrk crash.lsrk >"$S/faults.lsrk"
"$LASER" build "$S/faults.lsrk" --lean --release --target=native64 --emit-abi "$S/faults" --static-lib "$S/libfaults.a"
