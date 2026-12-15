"""Sample every oracle family for the standalone mutation runner."""
import sys
from pathlib import Path

def sample(lines):
    seen = {}
    for line in lines:
        family, _ = line.split()
        i = seen.get(family, 0)
        seen[family] = i + 1
        if family in ('digits','fields','sip') and i >= 64 and i%127: continue
        yield line

if __name__ == '__main__':
    expected = ''.join(sample(Path(sys.argv[1]).read_text().splitlines(True)))
    if '--write' in sys.argv:
        Path('oracle/golden.txt').write_text(expected)
    elif expected != Path('oracle/golden.txt').read_text():
        sys.exit('committed controls differ from current Rust')
