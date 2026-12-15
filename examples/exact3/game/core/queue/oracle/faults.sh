set -eu
cd "$TMPDIR"
mkdir -p seeds
cp "$Q"/{join,*.lsrk} "$Q"/oracle/{mutate.sh,wasm.mjs} seeds/
python3 - <<'PY'
from pathlib import Path
import re
prod=Path('queue.lsrk').read_text()
cases=Path('tests.lsrk').read_text()
assert cases.startswith(prod)
Path('seeds/providers.lsrk').write_text(prod[:prod.index('// Lease state')])
Path('seeds/cases.lsrk').write_text(re.sub(r'^pub fn test_gc_queue_', '@export_abi\npub fn test_gc_queue_', cases[len(prod):], flags=re.M))
PY
(cd seeds; bash mutate.sh)
for file in ${1:-$(cat seeds/join)}; do
    kmutate "seeds/$file" --root seeds --run 'bash mutate.sh' --max 40 --jobs 1 --out "$TMPDIR/$file.tsv" >"$file.mutations" 2>&1 || { tail -12 "$file.mutations"; exit 1; }
    tail -4 "$file.mutations"
done
