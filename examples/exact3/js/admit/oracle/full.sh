source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
set -eu
source "$LANE_ROOT/laser/examples/exact3/js/admit/oracle/join.sh"
here="$PWD"
cd "$TMPDIR"
"$LASER" check admit.lsrk --target=native64
"$LASER" verify admit.lsrk --lean --target=native64 > proof.log
"$LASER" verify admit.lsrk --lean --target=wasm32 > wasm-proof.log
"$LASER" build admit.lsrk --lean --target=native64 --release --emit-abi full >full.log
head -3 full.log
"$LASER" build admit.lsrk --lean --target=wasm32 --release
bash "$here/oracle/native.sh"
cmp "$here/matrix.lsrk" matrix.lsrk
node "$here/oracle/wasm.js"
