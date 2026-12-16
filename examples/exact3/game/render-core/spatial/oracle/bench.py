"""Report the observer samples from the same optimized executable as placement."""
import csv
from pathlib import Path
import random
import statistics
import subprocess
import sys


def summary(path):
    print(path.read_text(), end='')
    rows = list(csv.DictReader(path.open()))
    for name in ['seek','refit']:
        cases = [r for r in rows if r['workload']==name]
        assert len(cases)==21
        # bench.rs also checks the exact capacity difference from both runtime layouts.
        assert all(0 < int(r['k_bytes']) < int(r['rust_bytes']) for r in cases)
        for arm in ['k_ns','control_ns']:
            changes = [100*(int(r[arm])/int(r['rust_ns'])-1) for r in cases]
            rng = random.Random(387)
            boot = sorted(statistics.median(rng.choices(changes,k=len(changes))) for _ in range(10000))
            print(name,arm,'paired median percent and bootstrap 95% interval',
                  statistics.median(changes),boot[250],boot[9750])


if __name__=='__main__':
    raw = subprocess.check_output([sys.executable,'../oracle/group.py','bench'],text=True)
    print(raw,end='')
    folder = next(s[len('Logs in '):] for s in raw.splitlines() if s.startswith('Logs in '))
    summary(Path(folder)/'paths.csv')
