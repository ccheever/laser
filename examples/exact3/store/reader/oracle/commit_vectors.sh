# Regenerate the committed vectors from this run's harvest and generator.
set -euo pipefail
python3 oracle/collect.py oracle/vectors.bin.gz
cp "$S/generated/budget.lsrk" oracle/budget.lsrk
python3 - <<'PY'
import gzip, os
from pathlib import Path
k = (Path(os.environ['S']) / 'partv.lsrk').read_text()
k = k[k.index('pub fn test_'):]
Path('oracle/vectors.lsrk.gz').write_bytes(gzip.compress(k.encode(), mtime=0))
print(k.count('pub fn test_'), 'part vectors committed')
PY
