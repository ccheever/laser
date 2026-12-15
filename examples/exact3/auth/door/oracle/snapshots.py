"""Compare unmodified base files with the numbered integration snapshots."""
from pathlib import Path


def verify_base(root):
    published = root.parents[1] / 'base' / 'snapshot'
    releases = sorted((p for p in published.iterdir()
                       if p.is_dir() and p.name.isdigit()), key=lambda p: int(p.name))
    assert releases, 'no published base snapshots'
    local = root / 'vendor' / 'base'
    result = {}
    for path in sorted(local.rglob('*.lsrk')):
        name = path.relative_to(local)
        data = path.read_bytes()
        matches = [p.name for p in releases if (p / name).is_file()
                   and (p / name).read_bytes() == data]
        print(f'vendor/base/{name} matches {" ".join(matches) or "no snapshot"}', flush=True)
        assert matches, f'private fork of base/{name}'
        assert matches[-1] == releases[-1].name, f'base/{name} needs snapshot {releases[-1].name}'
        result[str(name)] = matches
    assert result, 'no vendored base files'
    return result
