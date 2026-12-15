set -euo pipefail
cd "$TMPDIR"
sed '/^pub fn test_gc_queue_/i\
@export_abi
' tests.lsrk > replay.lsrk
"$LASER" build replay.lsrk --target=wasm32 --lean --release -o replay.wasm >wasm-build.log
node "$Q/oracle/wasm.mjs" replay.wasm "$(grep -c '^pub fn test_gc_queue_' tests.lsrk)" >wasm.log
cat wasm.log
