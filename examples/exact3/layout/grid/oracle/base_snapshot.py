"""Check grid's vendored base inputs even in a grid-only source archive."""
import hashlib
from pathlib import Path

# SHA-256 from examples/exact3/base/snapshot/007/INDEX.md.
version = '007'
directory = Path('vendor/base') / version
expected = {
    'fields.lsrk': '05063c8d6ec91a38418759f5bcba48064cafaa9627c9fd4c8435560f88aba581',
    'number.lsrk': '19fd12c61a34c726c50edc41fd13807c99934d4a04789f03fcfea35446cfbbee',
    'text.lsrk': 'dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866',
}


def verify():
    files = set(directory.parent.rglob('*.lsrk'))
    if files != {directory/name for name in expected}:
        raise ValueError('unexpected or missing vendored base file')
    published = Path('../../base/snapshot')
    latest = None
    if published.is_dir():
        latest = max((p for p in published.iterdir() if p.is_dir() and p.name.isdigit()),
                     key=lambda p: int(p.name))
    hashes = {}
    for path in sorted(files):
        contents = path.read_bytes()
        digest = hashlib.sha256(contents).hexdigest()
        if digest != expected[path.name]:
            raise ValueError(f'{path} differs from published base snapshot {version}')
        if latest and contents != (latest/path.name).read_bytes():
            raise ValueError(f'{path} needs refresh from {latest}')
        print(f'{path} matches base snapshot {latest.name if latest else version}')
        hashes[path.name] = digest
    return dict(snapshot=version, sha256=hashes)
