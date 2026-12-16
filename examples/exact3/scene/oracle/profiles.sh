#!/usr/bin/env bash
set -eu
cd "$TMPDIR"
python3 - <<'PY'
from pathlib import Path
import os
raw=(Path(os.environ["RUST_TREE"])/"scene/src/walk_stub.rs").read_text().split("impl Role")[0]
Path("stock-facts.rs").write_text(raw)
counter=(Path(os.environ["SCENE_DIR"])/"oracle/adapter/counter.rs").read_text()
Path("port-facts.rs").write_text(raw[:raw.index("        if let Some(work)")]+counter+"    }\n}\n")
PY
for checked in on off; do
    debug=off
    if [ "$checked" = off ]; then debug=on; fi
    "$1" --edition 2021 -O -C "overflow-checks=$checked" -C "debug-assertions=$debug" \
        "$SCENE_DIR/oracle/growth.rs" -L . -l static=scene -o growth
    ./growth "$checked"
done
