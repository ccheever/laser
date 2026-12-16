"""Page Rust answers into a suite that imports the shared modules.

The suite joins the crate after its imports, as game/core does, so a
private copy that clashed with a public gd_ name would fail to build.
Writes $S/shared/suite.lsrk beside copies of the shared modules.
"""
from pathlib import Path
import json, os, re, shutil, struct

d = Path(os.environ['S'])
here = Path(__file__).resolve().parents[1]
crate = here.parent
out = Path(os.environ.get('SHARED_OUT', d / 'shared'))
out.mkdir(exist_ok=True)
for f in here.glob('*.lsrk'):
    shutil.copy(f, out / f.name)

# Family -> replay through the shared API. Every vector of each is used.
routes = {'gdsequal': 'gdr_replay_gdsequal', 'schema': 'gdr_replay_schema',
          'evolution': 'gdr_replay_evolution', 'convert': 'gdr_replay_convert',
          'pathname': 'gdr_replay_pathname', 'slot': 'gdr_replay_slot',
          'gdsvalue': 'gdr_replay_gdsvalue', 'gdsfragment': 'gdr_replay_gdsfragment',
          'gdsdecode': 'gdr_replay_gdsdecode', 'gdssort': 'gdr_replay_gdssort', 'gdsfields': 'gdr_replay_gdsfields', 'gdsevolve': 'gdr_replay_gdsevolve',
          'gdsdeclare': 'gdr_replay_gdsdeclare', 'gdshandles': 'gdr_replay_gdshandles',
          'sort': 'gdr_replay_sort'}
families = {}
for line in (d / 'vectors.txt').read_text().splitlines():
    name, data = line.split()
    if name in routes:
        families.setdefault(name, []).append(bytes.fromhex(data))
assert set(families) == set(routes), set(routes) - set(families)

parts = [(d / 'gd.lsrk').read_text(), (crate / 'oracle/replay.lsrk').read_text()]
parts += [f.read_text() for f in sorted((crate / 'oracle').glob('replay_*.lsrk'))]
parts.append((here / 'oracle/replay.lsrk').read_text())


def page(name, fn, rows, start):
    blob = b''.join(struct.pack('<I', len(r)) + r for r in rows)
    literal = ''.join(f'\\x{x:02x}' for x in blob)
    return f'''
@export_abi
pub fn test_gds_rust_{name}_{start}() -> bool:
	let data=b"{literal}"
	var at: u32=0
	for i in 0..<{len(rows)}:
		let n=data.read_u32_le(at)
		let tail=data.tail(at+4)
		if not {fn}(tail.take(n)): return false
		at=at+4+n
	return at==data.len
'''


# GDS_ONLY=family GDS_PAGE=1 isolates rows while debugging.
size = int(os.environ.get('GDS_PAGE', 128))
only = os.environ.get('GDS_ONLY')
# SHARED_HARNESS=1 writes harness.lsrk instead: the same handlers behind
# one exported entry, for the generated comparison (fuzz.sh).
fuzz = ['schema', 'gdsvalue', 'gdsevolve', 'convert', 'gdsdeclare']
if os.environ.get('SHARED_HARNESS'):
    only = 'none'
    lines = [f'\tif family=={i}: return {routes[name]}(v)\n' for i, name in enumerate(fuzz)]
    parts.append('\n@export_abi\npub fn gds_fuzz_row(family: u32, v: Slice[u8]) -> bool:\n' + ''.join(lines) + '\treturn false\n')
for name, rows in families.items():
    if only and name != only:
        continue
    for start in range(0, len(rows), size):
        parts.append(page(name, routes[name], rows[start:start + size], start))

# One flipped payload byte per family must be refused.
flips = [('gdsequal', 0, -9), ('gdsequal', 1, -9), ('schema', -2, -1), ('evolution', 0, -1),
         ('convert', 0, -1), ('gdsvalue', 0, -1), ('gdsvalue', 3, -20), ('gdsfragment', 8, -1),
         ('gdsfragment', 2, 12), ('gdsdecode', 3, -1), ('gdsdecode', 10, 12), ('convert', 1, -5), ('pathname', 1, -1), ('slot', 0, -33),
         ('gdssort', 100, -1), ('gdssort', 101, -1), ('gdssort', 60, 1), ('sort', 9, -1),
         ('gdsfields', 0, -1), ('gdsfields', 1, -4), ('gdsfields', 5, -13), ('gdsfields', 4, -6),
         ('gdshandles', 0, -1), ('gdshandles', 3, -9), ('gdshandles', 7, 12)]
for i, (name, row, pos) in enumerate(flips):
    if only:
        break
    data = bytearray(families[name][row])
    data[pos] ^= 1
    literal = ''.join(f'\\x{x:02x}' for x in data)
    parts.append(f'''
@export_abi
pub fn test_gds_bad_{name}_{i}() -> bool:
	return not {routes[name]}(b"{literal}")
''')
body = ''.join(parts)
words = set(re.findall(r'\b\w+\b', body))
# Import each used function, and each record its signature names.
for f in sorted(here.glob('*.lsrk')):
    for name, sig in re.findall(r'(?m)^pub fn (\w+)(.*)$', f.read_text()):
        if name in words:
            words |= set(re.findall(r'\bGds\w+', sig))
imports = []
for f in sorted(here.glob('*.lsrk')):
    if f.name.endswith('_test.lsrk'):
        continue
    names = [n for n in re.findall(r'(?m)^pub (?:fn|record) (\w+)', f.read_text()) if n in words]
    if names:
        imports.append(f'from "{f.name}" import {", ".join(names)}\n')
target = 'harness.lsrk' if os.environ.get('SHARED_HARNESS') else 'suite.lsrk'
(out / target).write_text(''.join(imports) + body)
used = {k: len(v) for k, v in families.items()}
(out / 'replay.json').write_text(json.dumps(used))
print('shared replay', sum(used.values()), used)
