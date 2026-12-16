"""Run Cargo's unmodified build script on competing row and fixture errors."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

work = Path(sys.argv[1])
reference = Path((work / 'reference.path').read_text().strip())
artifacts = map(json.loads, (reference / 'artifacts.json').read_text().splitlines())
[builder] = [a['filenames'][0] for a in artifacts
             if a.get('reason') == 'compiler-artifact'
             and a['target']['kind'] == ['custom-build']
             and Path(a['target']['src_path']).parent.name == 'diag']


def blob(data):
    return 'b"' + ''.join(chr(n) if 32 <= n <= 126 and n not in (34, 92)
                          else f'\\x{n:02x}' for n in data) + '"'


def row(name='a.b', kind='finding', level='error', title='x', layer='x', rule='x'):
    return (f"[[diagnostic]]\nid='{name}'\nclass='{kind}'\nseverity='{level}'\n"
            f"title='{title}'\nlayer='{layer}'\nrule='{rule}'\n")


def capture(rows, inventory, valid=False, schema=None):
    table = ('budget.ids=2\n' + rows).encode()
    if schema is not None:
        table = schema.encode()
    wire = bytearray()
    with tempfile.TemporaryDirectory(dir=work) as directory:
        root = Path(directory)
        (root / 'tables').mkdir()
        (root / 'tables/diagnostics.toml').write_bytes(table)
        (root / 'fixtures').mkdir()
        for name, record, inputs in inventory:
            folder = root / 'fixtures' / name
            (folder / 'input').mkdir(parents=True)
            if record:
                (folder / 'record.json').write_bytes(b'{}')
            if inputs:
                (folder / 'input/file').write_bytes(b'x')
            wire.extend(len(name.encode()).to_bytes(4, 'little') + name.encode())
            wire.extend([record, inputs])
        result = subprocess.run([builder], cwd=root, capture_output=True,
                                env=dict(os.environ, CARGO_MANIFEST_DIR=directory, OUT_DIR=directory))
        assert result.returncode == (0 if valid else 1), result.stderr
        assert valid or result.stderr.startswith(b'error: '), result.stderr
        want = result.stderr.removeprefix(b'error: ').rstrip(b'\n')
    with (work / 'vectors').open('a') as vectors:
        if schema is not None:
            want = result.stderr.removeprefix(b'error: ').removesuffix(b'\n')
            assert valid or want.startswith(b'tables/diagnostics.toml does not parse: ')
            print(f'dg_schema_case(table: {blob(table)}, want: {blob(want)})', file=vectors)
            return
        print(f'dg_preflight_case(table: {blob(table)}, inventory: {blob(wire)}, want: {blob(want)})',
              file=vectors)


present = ('a.b', 1, 1)
extra = ('other', 1, 1)
capture(row('BAD', 'other', 'bad', ''), [extra])
capture(row() + row(kind='bad', level='bad'), [present, extra])
capture(row(kind='bad', level='bad', title=''), [])
capture(row(level='bad', title=''), [])
capture(row(kind='usage', level='warning', layer=''), [])
for fields in [dict(title=' '), dict(layer=''), dict(rule='')]:
    capture(row(**fields), [])
for record, inputs in [(0, 1), (1, 0), (0, 0)]:
    capture(row(), [('a.b', record, inputs), extra])
capture(row() + row('X'), [extra])
capture(row(), [present, extra])
capture(row(), [present, ('.ignored', 0, 0)], valid=True)
capture(row() + row('a.c'), [('a.c', 1, 1), present], valid=True)

for bad in [
    '', 'bad=1', 'budget.ids=1', 'budget.ids=true', 'budget=[]', 'budget={}',
    'budget.ids=-1', 'budget.ids=1e999', 'budget.ids=1\ndiagnostic=[{}]',
    'budget.ids=1\ndiagnostic=[[]]', 'budget.ids=1\ndiagnostic=[2001-01-01]',
    'budget.ids=1\ndiagnostic=[{id=123}]', 'budget.ids=1\ndiagnostic=[{id=1.5}]',
    'budget.ids=1\ndiagnostic=9223372036854775808',
    'budget.ids=1\ndiagnostic=[9223372036854775808]',
    'budget.ids=1\ndiagnostic=[{id=9223372036854775808}]',
    'bad=1\nother=18446744073709551616', 'budget.ids=18446744073709551616',
    'budget.ids=-9223372036854775809', 'budget.ids=0xfffffffffffffffff',
    'budget.ids=1\ndiagnostic=[', 'budget.ids=1\ndiagnostic=[]\ndiagnostic=[]',
    'budget.ids=1\ndiagnostic=[{id="z", title=true}]', 'budget.ids="\x01"',
    'budget.ids=1\n' + row() + 'unknown = 1\n',
]:
    capture('', [], schema=bad)
for budget in ['[1]', '[1,2]', '{ids=18446744073709551615}', '{ids=0xffffffffffffffff}',
               '{ids=0o1000000000000000000000}', '{ids=+9_223_372_036_854_775_808}']:
    capture('', [present], valid=True, schema='budget='+budget+"\ndiagnostic=[['a.b','x','usage','error','a','b']]")
