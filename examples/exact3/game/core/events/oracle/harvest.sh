#!/bin/bash
set -euo pipefail
out=$TMPDIR
export EVENTS_LOG="$out/trace.bin" CARGO_TARGET_DIR="$out/harvest-target" CARGO_PROFILE_DEV_DEBUG=0
python3 - <<'PY'
from pathlib import Path
import os,shutil
root=Path(os.environ['TMPDIR'])/'harvest'
shutil.copytree(os.environ['RUST_TREE'],root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
p=root/'game/core/src/input.rs'
oracle=Path(os.environ['E'])/'oracle'
p.write_text(p.read_text().replace('pub(crate) fn admit(', 'fn admit_reference(')
             +(oracle/'adapter/frame.rs').read_text()+(oracle/'harvest.rs').read_text())
PY
cd "$out/harvest/game"
cargo test --message-format=json --locked --offline -p exact-game-core --test suite -- input:: input_fixes:: input_tags:: held:: --test-threads=1 >"$out/harvest.log" 2>&1 || {
    tail -50 "$out/harvest.log"
    exit 1
}
grep '^test result:' "$out/harvest.log"
