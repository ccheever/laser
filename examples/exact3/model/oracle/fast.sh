# Both kmutate stages run in the same private copy. Reuse its module.
set -eu
export S="${TRIAL_DIR:-$PWD/trial}"
if [[ ${1:-} == replay ]]; then
    node oracle/wasm.js
    node oracle/guard.js "$S/model.wasm"
    node oracle/whitespace.js
    exit
fi
bash oracle/join.sh
cat oracle/loans.lsrk oracle/guards.lsrk oracle/bounds.lsrk oracle/ledger.lsrk oracle/adapter/encode.lsrk >> "$S/model.lsrk"
cp oracle/carrier.txt "$S/reference-cap.log"
mkdir -p "$S/fast"
python3 - "$S" "${1:-all}" <<'PY'
import gzip,json,sys
from pathlib import Path
s=Path(sys.argv[1])
vectors=json.loads(gzip.decompress(Path('oracle/vectors.json.gz').read_bytes()))
vectors+=json.loads(Path('oracle/audit.json').read_text())
(s/'vectors.json').write_text(json.dumps(vectors))
modes={'serde':range(12,22),'checkpoint':[4],'text':[1,2,3,4,5],'all':range(1,22)}
subset=[v for v in vectors if v[0] in modes[sys.argv[2]] and v[0]!=7]
assert subset
(s/'fast/vectors.json').write_text(json.dumps(subset))
PY
"$LASER" build "$S/model.lsrk" --dev --target=wasm32 --lean -o "$S/model.wasm" > "$S/build.log"
S="$S/fast" node oracle/wasm.js "$S/model.wasm"
