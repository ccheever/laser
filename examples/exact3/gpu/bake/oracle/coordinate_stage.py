"""Isolate one coordinate vector family for the first stage of a fault."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

from owned_cases import pack, suite


def unit(mode):
    yield Path('owned/streaming.lsrk').read_text()
    helpers = Path('oracle/replay.lsrk').read_text()
    if mode != 'streaming':
        yield Path('coordinate_one.lsrk').read_text()
        yield helpers[:helpers.index('fn gb_unpack')]
        for i, line in enumerate(Path('oracle/vectors').read_text().splitlines()):
            if line.startswith('coordinate '):
                _, src, dst = line.split()
                yield (f'pub fn test_coordinate_{i}() -> bool:\n\tfacets no_gc, fuel\n'
                       f'\treturn gb_compare(input: {pack(src)}, expected: {pack(dst)})')
    if mode != 'coordinate_one':
        yield helpers[helpers.index('fn gb_unpack'):helpers.index('fn gb_ranges')]
        yield from suite('streaming')


def run(mode, mutation=None):
    text = '\n'.join(unit(mode))
    if mutation:
        old, new = mutation
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        path = Path(tmp, 'coordinate.lsrk')
        path.write_text(text)
        result = subprocess.run([os.environ['LASER'], 'test', str(path), '--json',
                                 '--native-timeout-ms', '20000'], stdout=subprocess.PIPE)
    report = json.loads(result.stdout)
    assert not report['entry_errors'] and not report['fuel_exhausted']
    entry, = report['entries']
    assert entry['status'] == 'complete' and entry['path'] == str(path)
    if not mutation:
        assert result.returncode == 0 and report['ok'], report['failures'][:1]
    else:
        assert result.returncode == 1 and report['failed'], mutation
        failed = [t['name'] for t in entry['tests'] if t['status'] == 'failed']
        assert any(t.startswith('test_coordinate_') for t in failed), failed
        assert any(t.startswith('test_streaming_') for t in failed), failed
        print(f'{old!r} -> {new!r}')


if __name__ == '__main__':
    mode, = sys.argv[1:]
    if mode == 'faults':
        for change in [('b==uint and has_uint', 'b==uint'),
                       ('else if a==uint', 'if a==uint'),
                       ('one=fresh', 'one=uint'),
                       ('one=b', 'one=a'),
                       ('if node.id==id:', 'if node.id!=id:'),
                       ('fresh+%1', 'fresh+%2')]:
            run('both', change)
    else:
        assert mode in ('coordinate_one', 'streaming', 'both')
        run(mode)
