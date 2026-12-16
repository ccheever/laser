set -eu
# Use only the published file, under the same sibling import a consumer uses.
dst="$K_WORK/import_trial"
mkdir -p "$dst"
python3 oracle/publish.py >"$dst/rebuilt.lsrk"
cmp shared/stdlib_trials.lsrk "$dst/rebuilt.lsrk"
cp shared/stdlib_trials.lsrk oracle/import_trial.lsrk "$dst/"
cd "$dst"
for target in native64 wasm32; do
  "$LASER" verify import_trial.lsrk --lean --target="$target" --json > "$target.json"
done
CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld "$LASER" test import_trial.lsrk --target=native64 --json >tests.log
python3 - <<'PY'
import json
from pathlib import Path
r = json.loads(Path("tests.log").read_text())
entry, = r["entries"]
assert r["ok"] and r["passed"] and len(r["arms"]) == 3 and not r["entry_errors"]
assert entry["path"] == "import_trial.lsrk" and entry["status"] == "complete"
print("Shared stdlib import passed", r["passed"], "tests on", r["arms"])
PY
if command -v wasm-ld >/dev/null; then
  "$LASER" build import_trial.lsrk --target=wasm32 --release --lean --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o import_trial.wasm
  node "$EXACT3_DIR/engine/wire/oracle/wasm.js" import_trial.wasm >wasm.log
  cat wasm.log
else
  rm -f wasm.log
  echo "wasm-ld unavailable, verified shared module without linking"
fi
