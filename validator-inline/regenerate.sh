#!/bin/sh
# @ref LLP 0002.003#34-producers — reproduce compiler output before checking its pinned input bytes.
set -eu
cd "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
export LAKE_JOBS=1
export LEAN_NUM_THREADS=1
export PYTHONDONTWRITEBYTECODE=1
mkdir -p raw/inline

# Only the exporter and compiler dependencies are needed; the audit reads inline.bin.
lake build SInline.Export
# The driver lives outside the repository: the S6 kernel-source audit counts
# every .lean file under validator-inline/, including ignored raw/ files.
driver=$(mktemp -d "${TMPDIR:-/tmp}/inline-regenerate.XXXXXX")
trap 'rm -rf "$driver"' EXIT
cat > "$driver/Regenerate.lean" <<'LEAN'
import SInline.Export
#eval SInline.Export.main
LEAN
lake env lean -M 30000 "$driver/Regenerate.lean"
python3 - <<'PY'
import json
from pathlib import Path
import struct
for name in ('v2', 'inline'):
    path = Path('raw/inline') / name
    words = json.loads(path.with_suffix('.json').read_text())['words']
    path.with_suffix('.bin').write_bytes(struct.pack('<' + str(len(words)) + 'I', *words))
PY
shasum -a 256 -c inputs.sha256
