"""Validate both line conventions without rewriting a lane's files.

The keys mutation receipts pin both group.py and join.py. Use that
exact join to validate a temporary copy of the metadata and to build
and test the actual sources from the checkout.
"""
import csv
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile

import join

check_inventory = join.manifest


def manifest():
    root = join.root
    with (root/'inventory.csv').open() as stream:
        inventory = list(csv.DictReader(stream))
    totals = {r['rust_path']: int(r['rust_lines']) for r in inventory}
    if os.getenv('RUST_TREE') and 'build' not in sys.argv:
        rust = Path(os.environ['RUST_TREE'])
        for path,total in totals.items():
            assert (rust/path).read_bytes().count(b'\n')+1 == total, path
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        stage = Path(tmp)
        for name in ('GROUPS.tsv','inventory.csv','coverage.csv'):
            shutil.copyfile(root/name,stage/name)
        for group in {r['group'] for r in inventory} - {'schedule'}:
            ledger = root/group/'coverage.csv'
            dest = stage/group/'coverage.csv'
            dest.parent.mkdir()
            if group not in ('keys','values'):
                shutil.copyfile(ledger,dest)
                continue
            with ledger.open() as stream:
                rows = list(csv.DictReader(stream))
            for r in rows:
                path = r['rust_path']
                assert int(r['rust_lines'])+1 == totals[path], path
                r['rust_lines'] = totals[path]
            with dest.open('w') as stream:
                writer = csv.DictWriter(stream,rows[0].keys(),lineterminator='\n')
                writer.writeheader()
                writer.writerows(rows)
        try:
            join.root = stage
            return check_inventory()
        finally:
            join.root = root


def collect_keys(work):
    # The independent keys audit stages a second disposable checkout.
    # Require the fresh run's own receipt before publishing its results.
    logs = (work/'keys.log').read_text().splitlines()
    [audit] = [Path(s.removeprefix('Work directory ')).resolve()
               for s in logs if s.startswith('Work directory ')]
    [receipt] = [Path(s.removeprefix('Evidence in ')).resolve()
                 for s in logs if s.startswith('Evidence in ')]
    assert audit.parent == Path(os.environ['CARGO_TARGET_DIR']).resolve()
    assert receipt == audit/'render-core/keys/evidence.json'
    data = json.loads(receipt.read_text())
    assert data['mutations']['faults'] and data['rungs']['2']['refused']
    shutil.copyfile(receipt,work/'examples/exact3/game/render-core/keys/evidence.json')


if __name__ == '__main__':
    join.work = Path(sys.argv[1])
    join.mode = sys.argv[2]
    join.manifest = manifest
    join.main()
    if join.mode=='check':
        collect_keys(join.work)
