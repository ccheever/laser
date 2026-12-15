"""Project landed group rows onto the pinned aggregate counts.

Run at the crate root after reading the group evidence. No group file is
written. Use --write only after checking the combined build.
"""
from pathlib import Path
import argparse
import csv
import json
import re

ROOT = Path(__file__).resolve().parents[1]


def read(path):
    with path.open(newline='') as stream:
        return list(csv.DictReader(stream))


def project():
    rows = read(ROOT/'coverage.csv')
    current = {row['rust_path']: row for row in rows}
    with (ROOT/'GROUPS.tsv').open() as stream:
        groups = list(csv.DictReader(stream, delimiter='\t'))
    for group in groups:
        folder = ROOT/group['group']
        ledger = folder/'coverage.csv'
        if not ledger.exists():
            continue
        paths = set(group['paths'].split(','))
        seen = set()
        for row in read(ledger):
            path = row['rust_path']
            if path not in paths or path in seen:
                raise ValueError(f'{ledger}: duplicate or foreign row {path}')
            seen.add(path)
            dest = current[path]
            if int(row['rust_lines']) not in (int(dest['rust_lines']),int(dest['rust_lines'])-1):
                raise ValueError(f'{ledger}: unexpected line count for {path}')
            if int(row['rung']) <= int(dest['rung']):
                continue
            evidence = folder/'evidence.json'
            if not evidence.exists() or not json.loads(evidence.read_text()):
                raise ValueError(f'{ledger}: missing group evidence for {path}')
            files = []
            for part in re.split(r'[;,\s]+',row['k_paths'].strip()):
                if not part:
                    continue
                f = folder/part
                if not f.is_file():
                    f = ROOT/part
                resolved = f.resolve()
                if not resolved.is_relative_to(ROOT) or not resolved.is_file():
                    raise ValueError(f'{ledger}: unknown K path {part}')
                files.append(str(resolved.relative_to(ROOT)))
            print(path, dest['rung'], '->', row['rung'], row['status'])
            dest.update(status=row['status'], rung=row['rung'], k_paths=' '.join(files),
                        notes=row['notes'])
    return rows


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write',action='store_true')
    args = parser.parse_args()
    updated = project()
    if args.write:
        with (ROOT/'coverage.csv').open('w', newline='') as stream:
            writer=csv.DictWriter(stream, fieldnames=updated[0].keys(), lineterminator='\n')
            writer.writeheader()
            writer.writerows(updated)
