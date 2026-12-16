"""Select existing Wasm replay tests for a cheap first mutation pass."""
from pathlib import Path
import re
import sys

path = Path(sys.argv[1])
name = sys.argv[2]
source = path.read_text()
prefix = 'dg' if name not in ('rows','diagnostic') else 'pt'
private = Path('oracle/private') / (name + '.lsrk')
names = set(re.findall(r'pub fn test_(\w+)', private.read_text())) if private.exists() else set()
vectors = Path('oracle/vectors').read_text().splitlines()
for i, line in enumerate(vectors):
    if prefix == 'pt':
        relevant = 'pt_replay(' in line and ('[piece' in line or 'TOML' in line)
    elif name in ('trees','walk'):
        relevant = 'op: 21,' in line or 'op: 25,' in line
    elif name == 'refusal':
        relevant = 'dg_preflight_case(' in line
    elif name == 'emit':
        relevant = 'op: 26,' in line or 'op: 27,' in line
    else:
        relevant = 'dg_replay(' in line
    if relevant:
        names.add(f'{prefix}_vector_{i:03}')
kept = set()
def select(m):
    if m[1] in names:
        kept.add(m[1])
        return m[0]
    return ''
source = re.sub(r'^(?:@export_abi\n)?pub fn (?:test|host)_(\w+)\([^\n]*\n(?:\t[^\n]*\n|\n)*',
                select, source, flags=re.M)
assert names and kept == names, names - kept
path.write_text(source)
