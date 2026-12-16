"""Reuse completed, isolated laser test executions only on byte-identical input."""
import hashlib
import json
import os
from pathlib import Path
from functools import lru_cache

LEDGER = Path('oracle/verified-faults.json')


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def pin():
    return os.environ.get('K_PIN') or os.environ['LASER_PIN']


def fixtures():
    return {str(p): sha(p) for p in sorted(Path('vendor').rglob('*.lsrk'))}


def environment():
    # Each .lsrk in the ledger is self-contained, including its Rust-derived
    # vectors, the K under test, its dependencies and the actual test code.
    return dict(compiler_pin=pin(), runner=sha(Path('oracle/test_report.py')),
                vendors=fixtures(), flags=['test', '--json', '--native-timeout-ms', '3600000'])


@lru_cache(maxsize=1)
def ledger():
    if not LEDGER.exists():
        return {}
    saved = json.loads(LEDGER.read_text())
    return saved['verified'] if saved['environment'] == environment() else {}


def matches(path, reject):
    entry = ledger().get(path.name)
    return entry is not None and entry == [sha(path), reject]


def record(work, report):
    positives = ['control_'+key for key in report['rung2']['controls']]
    negatives = list(report['rung2']['rejected'])
    for group in ('page', 'slots', 'holds', 'ties'):
        positives.append(group+'-tests')
        negatives.extend(report[group]['rejected'])
    result = {}
    for names, reject in ((positives, False), (negatives, True)):
        for stem in names:
            path = work/(stem+'.lsrk')
            assert path.name not in result and not any(line.startswith('from "') for line in path.read_text().splitlines()), path
            result[path.name] = [sha(path), reject]
    assert not report['failures'] and all(info['check']=='passed' for info in report['groups'].values())
    assert report['compiler_pin'] == pin() and report['totals']['rejected'] == len(negatives)
    data = dict(environment=environment(), verified=dict(sorted(result.items())))
    LEDGER.write_text(json.dumps(data, indent=2)+'\n')
