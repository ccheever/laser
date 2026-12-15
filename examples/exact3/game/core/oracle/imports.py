"""Probe each actual record layout, then emit the requested native provider."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
types = {name: (kind, body) for kind, name, body in re.findall(
    r'^(record|sum) (\w+):\n((?:\t[^\n]*\n)+)', (root/'types.lsrk').read_text(), re.M)}
declarations = {name: body for name, (kind, body) in types.items() if kind == 'record'}


def dependencies(names):
    order = {}

    def visit(name):
        if name in order:
            return
        kind, body = types[name]
        if kind == 'record':
            for field in body.splitlines():
                ty = field.split(': ')[1]
                if ty in types:
                    visit(ty)
        order[name] = None

    for name in names:
        visit(name)
    return list(order)


def provider(names):
    # Include sums in the experiment so a missing declaration cannot
    # masquerade as a compiler refusal of an actual layout.
    return ''.join(f'pub {types[n][0]} {n}:\n{types[n][1]}\n' for n in dependencies(names))


def probe(directory):
    accepted, refused = [], []
    for name in declarations:
        ty, field = name, 'row'
        while ty in declarations:
            first, ty = declarations[ty].splitlines()[0].strip().split(': ')
            field += '.' + first
        records = [r for r in dependencies([name]) if r in declarations]
        (directory / 'fields.lsrk').write_text(provider([name]))
        (directory / 'app.lsrk').write_text(
            f'from "fields.lsrk" import {", ".join(records)}\n'
            f'fn gc_probe(row: {name}) -> bool:\n\tfacets no_gc\n'
            f'\treturn {field}=={field}\n')
        p = subprocess.run([os.environ['LASER'], 'check', 'app.lsrk'], cwd=directory,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if p.returncode:
            old = 'public record fields require a fixed-width integer' in p.stdout
            layout = any(f'public record {r} needs a nonempty Copy layout' in p.stdout for r in records)
            if not (old or layout):
                raise RuntimeError(f'{name} failed to check for another reason: {p.stdout}')
            refused.append(name)
        else:
            accepted.append(name)
    return dict(accepted=accepted, refused=refused)


if __name__ == '__main__':
    dest = Path(sys.argv[1])
    with tempfile.TemporaryDirectory(dir=dest) as work:
        result = probe(Path(work))
    names = dependencies(sys.argv[2:] or ['GcTick', 'GcClock', 'GcDraw', 'GcEntity', 'GcRollKey', 'GcBlockResult'])
    assert set(names) <= set(result['accepted'])
    # GcPhase carries a checked 16-bit invariant. Keep its constructor private.
    assert 'GcPhase' not in names
    (dest / 'fields.lsrk').write_text(provider(names))
    (dest / 'imports.json').write_text(json.dumps({**result, 'used': names}, indent=2) + '\n')
    print('Native record imports', len(result['accepted']), '/', len(declarations), 'using', *names)
