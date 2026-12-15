# Regenerate the committed K vectors from this run's fixtures (faultsv, diskmut, cutv, small).
set -euo pipefail
python3 - <<'PY'
import gzip, os
from pathlib import Path
s = Path(os.environ['S'])
t = ''
for name in 'faultsv diskmut cutv small'.split():
    k = (s / (name + '.lsrk')).read_text()
    t += k[k.index('fn sf_equal(' if name == 'faultsv' else 'pub fn test_'):] + '\n'
Path('oracle/vectors.lsrk.gz').write_bytes(gzip.compress(t.encode(), mtime=0))
print(t.count('pub fn test_'), 'fault vectors committed')
PY
