"""Select complete definitions from the pinned K dependency copies."""
from pathlib import Path
import re

BASE = Path('vendor/base/006')
DATA = Path('vendor/data')
VENDOR = [BASE/'text.lsrk', BASE/'number.lsrk',
          *(DATA/(x+'.lsrk') for x in ('types', 'text', 'digest', 'codec', 'refusal'))]


def private_functions(path, names):
    # Only the store's own calls cross the boundary. Do not link unrelated
    # formatting tables, the decimal parser or extra ABI exports.
    source = path.read_text()
    parts = []
    for name in names:
        functions = re.findall(r'^pub (fn '+name+r'\([^\n]*\n(?:\t[^\n]*\n)+)', source, re.M)
        if len(functions) != 1:
            raise ValueError(f'{path}: expected one definition of {name}')
        parts.append(functions[0])
    return '\n'.join(parts)


def base_source(path):
    if path.name == 'number.lsrk':
        return private_functions(path, ['base_digits'])
    return private_functions(path, ['base_find', 'base_scalar', 'base_validate'])


def diagnostic_text():
    # Keep the work owner independent of the portable static library.
    return private_functions(BASE/'text.lsrk', ['base_scalar', 'base_validate']) + '\n' + \
        private_functions(DATA/'text.lsrk', ['gd_utf8'])


def verify_snapshots():
    published = Path('../../base/snapshot')
    snapshots = sorted((p for p in published.iterdir() if p.name.isdigit()), key=lambda p: int(p.name))
    if not snapshots:
        raise ValueError('Missing published base snapshots')
    results = {}
    for path in sorted(Path('vendor/base').rglob('*.lsrk')):
        name = path.relative_to(BASE)
        data = path.read_bytes()
        matches = [s.name for s in snapshots if (s/name).is_file() and (s/name).read_bytes() == data]
        print(path, 'matches base', ', '.join(matches) or 'none', flush=True)
        if snapshots[-1].name not in matches:
            raise ValueError(f'{path} differs from published base {snapshots[-1].name}')
        results[str(path)] = matches
    for required in ('number', 'fields', 'text'):
        if str(BASE/(required+'.lsrk')) not in results:
            raise ValueError(f'Missing vendored base dependency {required}')
    return results
