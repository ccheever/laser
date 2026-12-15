"""Probe each actual record layout, then emit the requested native provider."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
declarations = dict(re.findall(r'^record (\w+):\n((?:\t[^\n]*\n)+)',
                               (root / 'types.lsrk').read_text(), re.M))


def provider(names):
    return ''.join(f'pub record {name}:\n{declarations[name]}\n' for name in names)


def probe(directory):
    accepted, refused = [], []
    for name, body in declarations.items():
        field = body.strip().split(':')[0]
        (directory / 'fields.lsrk').write_text(provider([name]))
        (directory / 'app.lsrk').write_text(
            f'from "fields.lsrk" import {name}\n'
            f'fn gc_probe(row: {name}) -> bool:\n\tfacets no_gc\n'
            f'\treturn row.{field}==row.{field}\n')
        p = subprocess.run([os.environ['LASER'], 'check', 'app.lsrk'], cwd=directory,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if p.returncode:
            if 'public record fields require a fixed-width integer' not in p.stdout:
                raise RuntimeError(f'{name} failed to check for another reason: {p.stdout}')
            refused.append(name)
        else:
            accepted.append(name)
    return dict(accepted=accepted, refused=refused)


if __name__ == '__main__':
    dest = Path(sys.argv[1])
    with tempfile.TemporaryDirectory(dir=dest) as work:
        result = probe(Path(work))
    names = sys.argv[2:] or ['GcTick', 'GcClock', 'GcDraw', 'GcEntity', 'GcRollKey', 'GcBlockResult']
    assert set(names) <= set(result['accepted'])
    # GcPhase carries a checked 16-bit invariant. Keep its constructor private.
    assert 'GcPhase' not in names
    (dest / 'fields.lsrk').write_text(provider(names))
    (dest / 'imports.json').write_text(json.dumps({**result, 'used': names}, indent=2) + '\n')
    print('Native record imports', len(result['accepted']), '/', len(declarations), 'using', *names)
