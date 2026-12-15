#!/usr/bin/env bash
source env.sh
set -eu
(cd "$R"; cargo build --offline --locked --release -p exact-schema)
source env.sh
"$(cd "$R"; rustup which rustc)" --edition 2021 -O -Cpanic=abort -Clto=thin oracle/record.rs --extern exact_schema="$CARGO_TARGET_DIR/release/libexact_schema.rlib" "${sc_deps[@]}" -o "$S/record"
"$S/record" > "$S/vectors.tsv"
wc -l "$S/vectors.tsv"
python3 - <<'PYTHON'
from pathlib import Path
import os,json
keys=json.loads((Path(os.environ['R'])/'kernel/tables/schema.json').read_text())['enums']
(Path(os.environ['S'])/'families.rs').write_text('{enums!('+','.join(keys)+');}')
PYTHON
