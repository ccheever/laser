source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
source "$LANE_ROOT/laser/examples/exact3/data/crypto/oracle/env.sh"
# The target flag requires a standalone source. Preserve std bodies verbatim.
cat "$std/sha256.lsr" "$std/utf8.lsr" >"$1.lsr"
"$LASER" lower-k "$1.lsrk" >>"$1.lsr"
