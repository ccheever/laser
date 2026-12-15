if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
d="$JV_OUT"
export TMPDIR="$d"
mkdir -p "$d/adapter-build"
cat "$d/value.lsrk" oracle/adapter/transfer.lsrk > "$d/adapter-build/value.lsrk"
"$LASER" build "$d/adapter-build/value.lsrk" --target=native64 --release --lean --emit-abi "$d/adapter-build" --static-lib "$d/adapter-build/libjv.a" --json > "$d/adapter-build.json"
