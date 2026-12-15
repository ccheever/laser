source "$LANE_ROOT/lane-env.sh"
mkdir -p "$dir/member"
cp "$LANE_ROOT/rust/game/spatial/src/members.rs" "$dir/member/"
sed 's/Members::new/Observed::new/g' "$LANE_ROOT/rust/game/spatial/src/members_tests.rs" >"$dir/member/members_tests.rs"
cat oracle/run_trace.rs >>"$dir/member/members_tests.rs"
(cd "$LANE_ROOT/rust/game"; rustc --edition 2021 -O -C debug-assertions=yes --test "$dir/member/members.rs" -o "$dir/member/trace")
(cd "$dir/member"; ./trace --test-threads=1) | tee "$dir/run-harvest.log"
cat types.lsrk points.lsrk runs.lsrk oracle/run_trace.lsrk >"$dir/runs.lsrk"
"$LASER" verify "$dir/runs.lsrk" --lean --json >"$dir/run-lean.json"
python3 oracle/run_vectors.py "$dir/member" >>"$dir/runs.lsrk"
"$LASER" test "$dir/runs.lsrk" >"$dir/runs.log" 2>&1 || { tail -12 "$dir/runs.log"; exit 1; }
cat "$dir/runs.log"
