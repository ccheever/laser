"""Use the assigned Rust inventory as input, independent of the generated ledger."""
from pathlib import Path
import re


def inventory():
    plan = Path(__file__).resolve().parents[1] / 'PLAN.md'
    entries = re.findall(r'^\| (\w+) \| `([^`]+\.rs)` \| (\w+) \| (\d+) \|$',
                         plan.read_text(), re.M)
    rows = [dict(rust_path='game/core/' + name, rust_lines=lines, kind=kind,
                 status='untouched', rung='0', k_paths='', notes=group)
            for group, name, kind, lines in entries]
    assert len(rows) == len({row['rust_path'] for row in rows}) == 166
    assert sum(int(row['rust_lines']) for row in rows) == 55081
    return sorted(rows, key=lambda row: row['rust_path'])
