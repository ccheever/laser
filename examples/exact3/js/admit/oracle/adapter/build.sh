source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/js/admit"
cp oracle/adapter/lib.rs "$TMPDIR/adapter.rs"
python3 - <<'PY'
import os,re
from pathlib import Path
tmp=Path(os.environ['TMPDIR'])
src=(Path(os.environ['LANE_ROOT'])/'rust/js/admit/src/lib.rs').read_text()
types=src[src.index('#[derive'):src.index('impl AdmissionReport')]
assert 'fn ' not in types
(tmp/'types.rs').write_text(types)
body=Path('output.lsrk').read_text().split('fn ja_reason(')[1].split('fn ja_symbol(')[0]
strings=re.findall('text:b("[^"]*")',body)
assert len(strings)==56
(tmp/'reasons.rs').write_text('const REASONS:&[&str]=&['+',\n'.join(strings)+'];')
PY
cd "$TMPDIR"
clang -std=c11 -O3 -ffp-contract=off -c full/admit.c -o full.o
"$(cd "$LANE_ROOT/rust" && rustup which rustc)" --edition=2021 -O --crate-type=rlib --crate-name exact_js_admit adapter.rs -o libexact_js_admit.rlib
