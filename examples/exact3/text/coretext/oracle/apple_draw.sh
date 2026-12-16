#!/bin/bash
set -euo pipefail
cd "$d/shared"
# Resolve dependencies using Cargo's exact artifact paths for this target.
(cd "$RUST_TREE" && cargo build --offline --locked --release -p exact-scene --message-format=json) > scene-links
rustc -O --edition=2021 --crate-type rlib --crate-name laser_ct draw_abi.rs -Lnative=. -lstatic=draw
python3 - "$src/oracle/apple_draw.rs" "$RUST_TREE/apple/src/tier2_text.rs" <<'PY'
from pathlib import Path
import sys, json, shutil
# Include the same generated module as scene/src/lib.rs. The workspace
# can have distinct host and target copies of the scene dependencies.
outputs=[Path(x["out_dir"])/"exgl.rs" for x in map(json.loads,open("scene-links"))
         if x["reason"]=="build-script-executed" and "exact-scene" in x["package_id"]]
source,=outputs
shutil.copyfile(source,"exgl.rs")
app=Path(sys.argv[2]).read_text()
start=app.index('fn encode_raw_exgl(')
end=app.index('\n}',start)+2
Path('compare.rs').write_text(Path(sys.argv[1]).read_text()+'\n'+app[start:end]+'\n')
PY
cp "$d/links" links
python3 "$src/oracle/link.py" compare.rs compare
./compare | tee draw.log
