"""Check the single-file import, then exercise web's consumer in the build directory."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

files = Path(__file__).resolve().parents[1]
web = files.parent / 'web'
laser = os.environ['LASER']
wasm = sys.argv[1] == 'yes'
for name in ('io.lsrk', 'io_tests.lsrk'):
    shutil.copyfile(files / 'shared' / name, name)
report = {'sha256': hashlib.sha256(Path('io.lsrk').read_bytes()).hexdigest()}


def run(*args):
    return subprocess.check_output(args, text=True)


def test(name):
    source = Path(name + '.lsrk')
    count = len(re.findall(r'^pub fn test_', source.read_text(), re.M))
    result = json.loads(run(laser, 'test', source, '--json'))
    entry, = result['entries']
    assert entry['path'] == str(source) and entry['status'] == 'complete'
    assert not result['entry_errors'] and len(result['arms']) == 3
    assert result['ok'] and result['passed'] == count > 0, result
    out = dict(passed=count, arms=result['arms'], wasm32='skipped (no wasm-ld)')
    if wasm:
        binary = name + '.wasm'
        run(laser, 'build', source, '--release', '--lean', '--target=wasm32', '-o', binary)
        out['wasm32'] = int(run('node', files / 'oracle/shared.js', binary))
        assert out['wasm32'] == count
    return out


for target in ('native64', 'wasm32'):
    report[target] = {}
    for source in ('io.lsrk', 'io_tests.lsrk'):
        proof = json.loads(run(laser, 'verify', source, '--lean', '--target=' + target, '--json'))
        assert proof['ok'] and proof['lean_certify_ok'], proof
        report[target][source] = dict(approved=proof['lean_approved_sites'], total=proof['lean_total_sites'])
report['imports'] = test('io_tests')


# The value reader and its tests normally import SwIo. Substitute only
# the provider names in a temporary join. Use the consumer's own helpers.
def consumer():
    def read(path):
        return (web / path).read_text()

    def select(path, pattern):
        return re.search(pattern, read(path), re.M).group(0) + '\n'

    shutil.copyfile(web / 'shared/pointer.lsrk', 'pointer.lsrk')
    pieces = [select('types.lsrk', '^const SW_NONE:.*'), select('types.lsrk', '^const SW_UNIT:.*'),
              select('C/log.lsrk', '^const SW_LIMIT:.*'),
              select('vendor/api/api.lsrk', '^const SA_MAX_BATCH_BYTES:.*'),
              select('vendor/api/bytes.lsrk', r'^fn sa_compare\(.*(?:\n\t.*)+'),
              read('I/detached.lsrk')]
    for fn in ('range', 'advice'):
        pieces.append(select('I/values.lsrk', r'^pub fn sw_detached_' + fn + r'\(.*(?:\n\t.*)+'))
    for part in ('I/valuing.lsrk', 'oracle/valuing_helpers.lsrk', 'oracle/valuing_tests.lsrk',
                 'shared/io_tests.lsrk'):
        pieces.append(read(part))
    src = '\n'.join(pieces).replace('SwIo', 'SflIo').replace('sw_io_', 'sfl_io_')
    imports = {}
    for module, names in re.findall(r'^from "(.*?)" import (.*)$', src, re.M):
        imports.setdefault(module, set()).update(names.split(', '))
    header = ''.join(f'from "{m}" import {", ".join(sorted(names))}\n' for m, names in imports.items())
    Path('file_consumer.lsrk').write_text(header + re.sub(r'^from .*$', '', src, flags=re.M))
    return test('file_consumer')


report['web'] = consumer() if (web / 'shared/io_tests.lsrk').is_file() else 'skipped (web fixtures absent)'
Path('sfl-shared.json').write_text(json.dumps(report, indent=2) + '\n')
print('Sfl imports', report['imports'], 'web', report['web'])
