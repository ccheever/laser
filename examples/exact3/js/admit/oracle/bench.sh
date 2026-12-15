source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
set -eu
source "$LANE_ROOT/laser/examples/exact3/js/admit/oracle/join.sh"
cp oracle/bench.rs "$TMPDIR/"
cd "$LANE_ROOT/rust"
cargo build --offline --locked --release -p exact-js-admit
rustc_bin=$(rustup which rustc)
cd "$TMPDIR"
"$LASER" build admit.lsrk --lean --target=native64 --release --emit-abi full >full.log
bash "$LANE_ROOT/laser/examples/exact3/js/admit/oracle/adapter/build.sh"
args=(--edition 2021 -C opt-level=3 -C codegen-units=1 -C panic=abort -C lto=thin bench.rs)
"$rustc_bin" "${args[@]}" --extern exact_js_admit="$CARGO_TARGET_DIR/release/libexact_js_admit.rlib" -o stock
"$rustc_bin" "${args[@]}" --extern exact_js_admit=libexact_js_admit.rlib -C link-arg=full.o -o port
echo 'shorthand rewrite, 20000 calls per sample'
echo 'rust_ns,k_ns,rust_peak_rss_bytes,k_peak_rss_bytes'
for order in 'stock port' 'port stock' 'stock port' 'port stock' 'stock port'; do
  for arm in $order; do
    /usr/bin/time -l "./$arm" > "$arm.ns" 2> "$arm.rss"
  done
  echo "$(cat stock.ns),$(cat port.ns),$(awk '/maximum resident set size/{print $1}' stock.rss),$(awk '/maximum resident set size/{print $1}' port.rss)"
done
