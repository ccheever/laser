"""Verify the actual front end, published base bytes and group ledger."""
import csv
from pathlib import Path
import re


def compiler(version, expected):
    commit = re.search(r'\bgit=([0-9a-f]{40})\b', version)
    if not commit or commit[1] != expected:
        raise SystemExit(f'compiler pin mismatch, expected {expected}, got {version.strip()}')
    return commit[1]


def snapshots(root):
    # The group owns no private base files. Include all the lead's
    # published base modules and any nested copies under this group.
    versions = sorted((root.parents[1] / 'base/snapshot').glob('[0-9][0-9][0-9]'))
    copies = [root / 'vendor/base', *(root / 'attributes').rglob('vendor/base')]
    matched = {}
    for folder in copies:
        for path in sorted(folder.rglob('*.lsrk')):
            name = path.relative_to(folder)
            data = path.read_bytes()
            latest = next((v.name for v in reversed(versions)
                           if (v/name).is_file() and (v/name).read_bytes() == data), None)
            rel = path.relative_to(root).as_posix()
            if not latest:
                raise SystemExit(f'{rel} does not match any published base snapshot')
            matched[rel] = latest
    if not matched:
        raise SystemExit('missing base modules')
    for version in sorted(set(matched.values())):
        print('base snapshot', version, *(k for k, v in matched.items() if v == version), flush=True)
    return matched


def coverage(src, tree):
    def rows(path):
        with path.open(newline='') as f:
            yield from csv.DictReader(f)

    owned = list(rows(src/'coverage.csv'))
    by_path = {r['rust_path']: r for r in owned}
    assert len(owned) == len(by_path)
    for path in src.parent.rglob('coverage.csv'):
        if path.parent == src or 'vendor' in path.relative_to(src.parent).parts:
            continue
        for row in rows(path):
            if row.get('rust_path') in by_path:
                raise SystemExit(f'duplicate coverage in {path} for {row["rust_path"]}')
    for path, row in by_path.items():
        count = (tree/path).read_bytes().count(b'\n')
        assert count == int(row['rust_lines']), (path, count)
        assert row['kind'] == 'src' or row['status'] != 'complete'
        assert all((src / f).is_file() for f in row['k_paths'].split())
    return {path: int(r['rust_lines']) for path, r in by_path.items()}
