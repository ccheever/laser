source "$LANE_ROOT/lane-env.sh"
mkdir -p "$dir/large"
python3 oracle/large.py "$dir/tests" "$dir/large-tests"
(cd "$LANE_ROOT/rust/game"; CARGO_PKG_NAME=exact-game-spatial rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" --test "$dir/large-tests/spatial/main.rs" -o "$dir/harvest-large")
(cd "$dir/large"; "$dir/harvest-large" --test-threads=1 allocations::queries_allocate saves::asking_changes selection::a_nearest crowd::a_nearest filtered::a_filter_walks reach::a_request_reaches work::a_refresh_reads) | tee "$dir/large-harvest.log"
"$dir/main" "$dir/large" | tee "$dir/large-native.log"
