"""Only accept verbatim copies of the current published base snapshot."""
import os
from pathlib import Path


def verify():
    root = Path('vendor/base')
    latest = max(p for p in Path(os.getenv('CE_BASE_SNAPSHOTS','../../../base/snapshot')).iterdir() if p.name.isdigit())
    files = {}
    for path in sorted(root.rglob('*')):
        if not path.is_file():
            continue
        sub = path.relative_to(root)
        if sub.parts[0].isdigit():
            sub = Path(*sub.parts[1:])
        if path.read_bytes() != (latest / sub).read_bytes():
            raise ValueError(f'{path} differs from base snapshot {latest.name}')
        files[str(path)] = latest.name
        print(path, 'matches base snapshot', latest.name, flush=True)
    if not files:
        raise ValueError('empty base snapshot')
    return files


def providers():
    """Check other vendors against the checkout, even for non-base dependencies.

    A staged group assembly may omit upstream directories. Require the pinned
    file digests there too and compare every available canonical file.
    """
    import hashlib
    snapshots = Path(os.getenv('CE_BASE_SNAPSHOTS','../../../base/snapshot')).resolve()
    exact3 = snapshots.parents[1]
    manifest = Path('oracle/providers.tsv').read_text().splitlines()
    pinned = dict(line.split('\t') for line in manifest)
    files = sorted(p for p in Path('vendor').rglob('*') if p.is_file() and p.parts[1]!='base')
    if not files or set(pinned)!=set(map(str,files)):
        raise ValueError('vendor inventory differs from oracle/providers.tsv')
    matched = {}
    for path in files:
        payload = path.read_bytes()
        if hashlib.sha256(payload).hexdigest()!=pinned[str(path)]:
            raise ValueError(f'changed vendored file {path}')
        canonical = exact3 / path.relative_to('vendor')
        if not canonical.is_file() and os.getenv('CE_BASE_SNAPSHOTS'):
            matched[str(path)] = 'digest only'
            continue
        if canonical.read_bytes()!=payload:
            raise ValueError(f'{path} differs from provider {canonical}')
        matched[str(path)] = 'digest and checkout'
    print('vendored provider files checked', len(matched), flush=True)
    return matched
