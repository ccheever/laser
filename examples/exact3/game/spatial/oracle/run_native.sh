source "$LANE_ROOT/lane-env.sh"
export MEMBER_ABI="$dir/member/abi/runs.rs"
"$LASER" build "$dir/runs.lsrk" --release --lean --target=native64 --emit-abi "$dir/member/abi" --static-lib "$dir/member/libruns.a" --json >"$dir/member/native.json"
(cd "$LANE_ROOT/rust/game"; rustc --edition 2021 -O -C overflow-checks=yes "$here/oracle/runs.rs" -L "native=$dir/member" -l static=runs -o "$dir/member/replay")
(cd "$dir/member"; ./replay) | tee "$dir/run-native.log"
