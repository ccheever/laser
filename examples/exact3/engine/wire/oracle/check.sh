set -eu
export TMPDIR="$K_WORK"
name=$1
shift
dir="$TMPDIR/$name"
mkdir -p "$dir"
python3 "$EXACT3_DIR/engine/wire/oracle/join.py" "$@" > "$dir/$name.lsrk"
cd "$dir"
for target in native64 wasm32; do
  "$LASER" verify "$name.lsrk" --lean --target="$target" --json > "$target.json" || { head -c 2000 "$target.json"; exit 1; }
  node -e 'let r=require("./"+process.argv[1]+".json"); console.log(process.argv[1], r.lean_approved_sites, "/", r.lean_total_sites)' "$target"
done
CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld "$LASER" test "$name.lsrk" --target=native64 --json > tests.log 2>&1 || { tail -20 tests.log; exit 1; }
cat tests.log
"$LASER" build "$name.lsrk" --target=native64 --release --lean --emit-abi . --json >build.json
if ! command -v wasm-ld >/dev/null; then
  rm -f wasm.log
  echo "wasm-ld unavailable, verified wasm32 without linking"
  exit 0
fi
"$LASER" build "$name.lsrk" --target=wasm32 --release --lean --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o "$name.wasm"
node "$EXACT3_DIR/engine/wire/oracle/wasm.js" "$name.wasm" >wasm.log
cat wasm.log
