"""Each additional K implementation has an independent replay and dependency set.

The original sweep inputs remain unchanged. Stage one file for kmutate,
treating every linked prerequisite as a read-only vendor file. The ordinary
check recreates this tree and verifies its input and output digests.
"""
from pathlib import Path
import hashlib
import shutil
import tempfile

import sweep


def units(root):
    path = root / 'units'
    return sorted(path.glob('*.lsrk'))


def extras(file):
    return file.parent.parent / 'oracle' / file.stem


def dependencies(file):
    root = file.parent.parent
    for unit in (root / 'order').read_text().split():
        yield root / (unit + '.lsrk')
    for line in file.read_text().splitlines():
        if line.startswith('from "'):
            yield (file.parent / line.split('"')[1]).resolve()


def stage(file, path):
    (path / 'vendor').mkdir()
    order = []
    for i, dep in enumerate(dependencies(file)):
        key = f'vendor/u{i}_{dep.stem}'
        order.append(key)
        shutil.copyfile(dep, path / (key + '.lsrk'))
    shutil.copyfile(file, path / file.name)
    (path / 'order').write_text('\n'.join(order + [file.stem]) + '\n')
    o = path / 'oracle'
    o.mkdir()
    for name in ('vectors.txt', 'private.lsrk'):
        shutil.copyfile(extras(file) / 'cases.lsrk', o / name)


def verify(file, work, pin):
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path = Path(tmp)
        stage(file, path)
        for name in ('mutation-pins.tsv', 'kmutate.tsv'):
            shutil.copyfile(extras(file) / name, path / 'oracle' / name)
        return sweep.verify(path, pin)


def discover(file, work, env):
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path = Path(tmp)
        stage(file, path)
        return sweep.discover(path, work, env)


def sources(root):
    for file in units(root):
        for dep in dependencies(file):
            if dep.parent.name == 'units':
                yield dep
        yield file


def tests(root):
    parts = []
    for file in dict.fromkeys(sources(root)):
        o = extras(file)
        parts.append((o / 'cases.lsrk').read_text())
        if (o / 'regressions.lsrk').is_file():
            parts.append((o / 'regressions.lsrk').read_text())
    return '\n'.join(parts)
