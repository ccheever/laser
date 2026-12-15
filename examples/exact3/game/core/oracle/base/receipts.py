"""Bind each executable group to both pins before publishing the root receipt."""
from pathlib import Path
import hashlib
import json


def collect(root: Path, names, compiler: str, exact3: str):
    receipts = {}
    for group in names:
        path = root / group / 'evidence.json'
        raw = path.read_bytes()
        record = json.loads(raw)
        actual = record.get('compiler_pin', record.get('compiler'))
        rust = record.get('exact3_pin', record.get('exact3', record.get('rust')))
        if actual != compiler:
            raise ValueError(f'{group} used compiler {actual}, expected {compiler}')
        if rust != exact3:
            raise ValueError(f'{group} used Exact3 {rust}, expected {exact3}')
        receipts[group] = {'evidence': str(path.relative_to(root)), 'sha256': hashlib.sha256(raw).hexdigest()}
    return receipts
