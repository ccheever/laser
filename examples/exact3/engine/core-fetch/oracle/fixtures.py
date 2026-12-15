"""Regenerate in scratch, then compare with the committed answers."""
import gzip
import os
from pathlib import Path


def verify(name, actual):
    path = Path(name)
    if isinstance(actual, str):
        actual = actual.encode()
    out = Path(os.environ['TMPDIR']) / 'fixtures' / path
    out.parent.mkdir(parents=True, exist_ok=True)
    if path.suffix == '.gz':
        out.write_bytes(gzip.compress(actual, mtime=0))
        expected = gzip.decompress(path.read_bytes())
    else:
        out.write_bytes(actual)
        expected = path.read_bytes()
    if actual != expected:
        # FETCH_REFRESH=1 rewrites committed fixtures after a reviewed change.
        # The evidence records the switch; a passing check never sets it.
        if os.environ.get('FETCH_REFRESH')=='1':
            path.write_bytes(out.read_bytes() if path.suffix!='.gz' else gzip.compress(actual, mtime=0))
            print('refreshed', path)
            return path
        raise ValueError(f'{path} differs from regenerated fixture {out}')
    return out
