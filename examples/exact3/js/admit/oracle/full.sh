set -euo pipefail
bash "$JA_ROOT/oracle/native.sh"
cd "$TMPDIR"
node "$JA_ROOT/oracle/wasm.js"
