source /Users/ccheever/k-port/lanes/layout-unit/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch"
d="$TMPDIR/u"
cat types.lsrk audit_{text,source,typed,table,output}.lsrk unit_throughout.lsrk >"$d/audit.lsrk"
"$LASER" build "$d/audit.lsrk" --release --target=native64 --lean --emit-abi "$d" --json >"$d/audit.json"
clang -O3 -ffp-contract=off -dynamiclib "$d/audit.c" -o "$d/audit.dylib"
