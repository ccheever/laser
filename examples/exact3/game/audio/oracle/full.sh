#!/usr/bin/env bash
# After check.sh or check.sh build, replay both complete example streams.
set -euo pipefail
cd "$(dirname "$0")/.."
export S="${CARGO_TARGET_DIR:?}/game-audio"
export TMPDIR="$S" GA_CLANG="${GA_CLANG:-$(command -v clang)}" PATH="$PWD/oracle:$PATH"
python3 - <<'PY'
from pathlib import Path
import os
d = Path(os.environ['S'])
plain, heard = Path('oracle/digests.txt').read_text().split()
source = (d/'audio.lsrk').read_text()
for name, answer in [('audio_digest', plain), ('audio_heard_digest', heard)]:
    source += f'\n@export_abi\npub fn test_ga_long_{name}() -> bool:\n\treturn ga_{name}()==0x{answer}\n'
(d/'long.lsrk').write_text(source)
PY
"$LASER" test "$S/long.lsrk" --pilot-fuel 200000000 --json | tee "$S/full.json"
