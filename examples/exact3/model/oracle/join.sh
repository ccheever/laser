set -eu
cd "$(dirname "$0")/.."
: "${S:=$CARGO_TARGET_DIR/model-check}"
mkdir -p "$S"
cat verdict.lsrk storage.lsrk text.lsrk tags.lsrk protocol.lsrk record.lsrk checkpoint.lsrk schedule.lsrk app.lsrk "${1:-fixtures.lsrk}" engine.lsrk recovery.lsrk observe.lsrk step.lsrk trace.lsrk serde.lsrk instance.lsrk ledger.lsrk session.lsrk lib.lsrk > "$S/model.lsrk"
python3 - "$S/model.lsrk" <<'PY'
import re, sys
from collections import Counter
src=open(sys.argv[1]).read()
names=Counter(re.findall(r'^(?:pub )?(?:fn|const) (\w+)',src,re.M))
assert not [k for k,v in names.items() if v!=1]
missing=set(re.findall(r'\b(model_\w+)\(',src))-names.keys()
assert not missing, missing
PY
