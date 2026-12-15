"""Assemble the production or replay module without a Rust checkout."""
import re
from pathlib import Path

src = Path(__file__).resolve().parent


def join(parts):
    chunks = []
    for part in parts.split():
        code = (src / (part + '.lsrk')).read_text()
        if part == 'vendor/data/seam/request':
            code = next(line for line in code.splitlines()
                        if line.startswith('const SEAM_MAX_HOST_WORK_BYTES:'))
        chunks.append(code)
    lines = '\n'.join(chunks).splitlines()
    body = '\n'.join(line for line in lines if not line.startswith('from ')) + '\n'
    # Guard against silent resolution to zero and accidentally shadowed ROM.
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum) (\w+)', body, re.M)
    refs = set(re.findall(r'\b((?:pa|plan|base|num)_\w+)\(', body))
    if len(set(names)) != len(names):
        raise ValueError([name for name in set(names) if names.count(name) > 1])
    if refs - set(names):
        raise ValueError(sorted(refs - set(names)))
    return body


if __name__ == '__main__':
    print(join((src / 'order').read_text()), end='')
