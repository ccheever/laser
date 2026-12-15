source "$LANE_ROOT/lane-env.sh"
set -eu
cat selector.lsrk types.lsrk core.lsrk log.lsrk run.lsrk manifest.lsrk directory.lsrk heads.lsrk frames.lsrk walk.lsrk parts.lsrk native.lsrk >"$S/full.lsrk"
"$LASER" build "$S/full.lsrk" --lean --release --target=native64 --emit-abi "$S/full" --static-lib "$S/libfull.a" >"$S/rfull" 2>&1 || { head -6 "$S/rfull"; exit 1; }
head -4 "$S/rfull"
