# Regenerate the committed vectors from this run's fixtures: K tests (faultsv,
# diskmut, cutv, small), the Rust disk and cut traces and the explore
# transcripts (oracle/advance.sh) regression.py replays.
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
for name in 'disk', 'cuts', 'advance':
    Path(f'oracle/{name}.bin.gz').write_bytes(gzip.compress((s / (name + '.bin')).read_bytes(), 9, mtime=0))
PY
