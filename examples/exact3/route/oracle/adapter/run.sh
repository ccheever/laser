source "$(dirname "$0")/../env.sh"
python3 oracle/adapter/copy.py
python3 oracle/adapter/install.py
"$CC" -O3 -ffp-contract=off -c "$S/native/route.c" -o "$S/route_k.o"
"$AR" rcsD "$S/libroute_k.a" "$S/route_k.o"
python3 oracle/adapter/controls.py > "$S/controls.log" 2>&1 || { tail -45 "$S/controls.log"; exit 1; }
tail -1 "$S/controls.log"
probe="$PWD/oracle/adapter/capacity.rs"
cd "$S/integration"
export CARGO_TARGET_DIR="$S/integrated-target"
cargo test --offline --locked --no-fail-fast -p exact-route -p exact-core-route -- --test-threads=3
trap 'rm -f route/tests/route_capacity.rs' EXIT
cp "$probe" route/tests/route_capacity.rs
cargo test --offline --locked -p exact-route --test route_capacity -- --nocapture > "$S/capacity.log" 2>&1 || { cat "$S/capacity.log"; exit 1; }
grep 'chain checked at' "$S/capacity.log"
