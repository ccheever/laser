# Run inside a kmutate copy against the verified stock packets from check.sh.
set -euo pipefail
export JA_ROOT="$PWD" TMPDIR="$PWD"
source oracle/join.sh
cat guards_test.lsrk >>admit.lsrk
"$LASER" build admit.lsrk --target=wasm32 --release --lean
cd "$JA_CORPUS"
python3 - <<'PY'
from pathlib import Path
import hashlib, os
assert hashlib.sha256(Path('vectors.bin').read_bytes()).hexdigest()==(Path(os.environ['JA_ROOT'])/'oracle/vectors.sha256').read_text().strip()
PY
node "$JA_ROOT/oracle/guards.js" "$JA_ROOT/admit.wasm"
node "$JA_ROOT/oracle/mutation.js" "$JA_ROOT/admit.wasm"
node "$JA_ROOT/oracle/wasm.js" "$JA_ROOT/admit.wasm"
