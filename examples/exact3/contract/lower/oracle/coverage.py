"""Write the checked, newline-split inventory to stdout. Never edit a ledger."""
from pathlib import Path
import csv
import os
import sys

from inventory import audit, project

if __name__ == '__main__':
    root = Path(__file__).resolve().parents[1]
    tree = Path(os.environ.get('RUST_TREE') or Path(os.environ['LANE_ROOT'])/'rust')
    audit(root, tree)
    rows = project(root, tree)
    writer = csv.DictWriter(sys.stdout, fieldnames=rows[0].keys(), lineterminator='\n')
    writer.writeheader()
    writer.writerows(rows)
