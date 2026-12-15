#!/usr/bin/env bash
source env.sh
set -eu
(cd "$R"; cargo build --offline --locked --release --message-format=json -p exact-schema) > "$S/cargo.jsonl"
python3 - <<'PYTHON'
from pathlib import Path
import json, os
out=Path(os.environ["S"])
libs={}
for line in (out/"cargo.jsonl").read_text().splitlines():
    item=json.loads(line)
    if item["reason"]=="compiler-artifact":
        for path in item["filenames"]:
            if path.endswith(".rlib"):
                libs[item["target"]["name"]]=Path(path)
(out/"schema-rlib").write_text(str(libs["exact_schema"]))
(out/"num-dir").write_text(str(libs["exact_num"].parent))
PYTHON
sc_link_inputs
"$(cd "$R"; rustup which rustc)" --edition 2021 -O -Cpanic=abort -Clto=thin oracle/record.rs "${sc_deps[@]}" -o "$S/record"
"$S/record" > "$S/vectors.tsv"
wc -l "$S/vectors.tsv"
python3 - <<'PYTHON'
from pathlib import Path
import os,json
keys=json.loads((Path(os.environ['R'])/'kernel/tables/schema.json').read_text())['enums']
(Path(os.environ['S'])/'families.rs').write_text('{enums!('+','.join(keys)+');}')
PYTHON
