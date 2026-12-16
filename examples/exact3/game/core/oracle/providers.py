"""Check vendored providers and the Game Data prelude against their owners."""
from pathlib import Path
import re
import runpy
import sys

g = Path(__file__).resolve().parents[1]
data = g.parent / 'data'
snapshot = g.parents[1] / 'base/snapshot'
latest = max(path for path in snapshot.iterdir() if path.name.isdigit())
current = g / 'vendor/game/data/current'
base = g / 'vendor/base'


def check(path, expected):
    if sys.argv[1:] == ['--write']:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(expected)
    if path.read_bytes() != expected:
        sys.exit(f'{path} differs from its provider')


def pick(source, name):
    entry = re.search(rb'^@export_abi\npub fn ' + name + rb'\([^\n]*\n(?:\t[^\n]*\n)+', source, re.M)
    assert entry, name
    return entry.group()


for name in ['text.lsrk', 'number.lsrk', 'fields.lsrk']:
    check(base/name, (latest/name).read_bytes())
for path in sorted(base.glob('*.lsrk')):
    known = [p.name for p in sorted(snapshot.iterdir())
             if (p/path.name).is_file() and (p/path.name).read_bytes() == path.read_bytes()]
    assert latest.name in known, path
    print(path.relative_to(g), 'matches base', *known)
text = (base/'text.lsrk').read_bytes()
number = (base/'number.lsrk').read_bytes()
prelude = [pick(text, n) for n in (b'base_find', b'base_scalar', b'base_validate')]
prelude.append(pick(number, b'base_digits'))
# Keep the four complete functions byte-identical in the single-file join.
check(current/'primitives.lsrk', b'\n'.join(prelude))
sip = (data/'types.lsrk').read_bytes().split(b'\n\n', 1)[0]
assert sip.startswith(b'record GDSip:\n')
check(current/'sip.lsrk', sip+b'\n')
for name in ['text.lsrk', 'digest.lsrk']:
    check(current/name, (data/name).read_bytes())
print('Joined Game Data text, digest and GDSip match game/data')

for owner, names in [('math', ['lerp']), ('store', ['loan', 'slot'])]:
    for name in names:
        filename = name + '.lsrk'
        check(g/'shared'/filename, (g.parent/owner/'shared'/filename).read_bytes())
        print('shared/' + filename, 'matches game/' + owner)

# These providers belong to Store. Keep its original import tests beside
# the implementation so every joined build checks the consumer revision.
check(g/'shared/page_layout.lsrk', (g.parent/'store/base/page/layout.lsrk').read_bytes())
print('shared/page_layout.lsrk matches game/store/base/page/layout.lsrk')
sparse = (g.parent/'store/index/sparse.lsrk').read_bytes().replace(b'@export_abi\n', b'')
assert (g/'shared/scopetable.lsrk').read_bytes().startswith(sparse)
print('shared/scopetable.lsrk begins with the Store sparse operations')

for name in ['kind', 'banks', 'versions', 'detached', 'fetch', 'effective', 'meter']:
    owner = g.parent / 'store/shared'
    if name != 'kind':
        owner = owner/'core'
    for suffix in ['.lsrk', '_test.lsrk']:
        filename = name + suffix
        check(g/'shared'/filename, (owner/filename).read_bytes())
        print('shared/' + filename, 'matches', owner.relative_to(g.parent))

for name in ['records', 'migrate', 'shapes', 'values', 'diagnostics', 'fields', 'sort']:
    for suffix in (['.lsrk'] if name == 'records' else ['.lsrk', '_test.lsrk']):
        filename = name + suffix
        check(g/'shared'/filename, (data/'shared'/filename).read_bytes())
        print('shared/' + filename, 'matches game/data/shared')


def declarations(source):
    """Keep record field order and the labels, edit modes and types of calls."""
    code = re.sub(r'//[^\n]*', '', source)
    for name, fields in re.findall(r'^pub record (\w+):\n((?:\t[^\n]*\n)+)', code, re.M):
        yield 'record ' + name + ' ' + ', '.join(f.strip() for f in fields.splitlines() if f.strip())
    yield from re.findall(r'^pub (fn \w+\(.*\) -> [^:\n]+):', code, re.M)


# This list comes from the first publications. New declarations may be
# added without changing the types already used by renderer jobs.
for client in ('renderer', 'physics'):
    contract = (g/f'oracle/{client}.tsv').read_text().splitlines()
    assert contract[0] == 'file\tdeclaration'
    actual = {}
    for entry in contract[1:]:
        filename, expected = entry.split('\t')
        if filename not in actual:
            actual[filename] = set(declarations((g/'shared'/filename).read_text()))
        if expected not in actual[filename]:
            sys.exit(f'{filename} changed the published {client} declaration {expected}')
    print(len(contract)-1, 'published', client, 'declarations match')


# Core carries the newer Data records. The derive-specific layouts,
# named operations and the two sets of contact vectors come from Derive.
derive = g.parent/'derive'
for name in ['gdr_fields', 'gdr_codec', 'gdr_core', 'gdr_construct']:
    filename = name + '.lsrk'
    check(g/'shared'/filename, (derive/'shared'/filename).read_bytes())
check(g/'shared/deriveconstruct_test.lsrk', (derive/'shared/construct_test.lsrk').read_bytes())
vectors = runpy.run_path(str(derive/'oracle/core_shapes.py'))['vectors']
cases = vectors((derive/'oracle/core_shapes.txt').read_text())
check(g/'shared/deriverows_test.lsrk', (derive/'shared/core_test.lsrk').read_bytes()+cases.encode())
print('Four Game Derive modules and both clients match game/derive')
