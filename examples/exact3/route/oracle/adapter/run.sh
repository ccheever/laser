source "$(dirname "$0")/../env.sh"
python3 oracle/adapter/copy.py
python3 oracle/adapter/install.py
"$CC" -O3 -ffp-contract=off -c "$S/native/route.c" -o "$S/route_k.o"
"$AR" rcsD "$S/libroute_k.a" "$S/route_k.o"
cd "$S/integration"
export CARGO_TARGET_DIR="$S/integrated-target"
cargo test --offline --locked --no-fail-fast -p exact-route -p exact-core-route -- --test-threads=3
