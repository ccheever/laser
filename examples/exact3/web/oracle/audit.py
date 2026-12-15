"""Run all available kmutate edits and allow only reviewed equivalents."""
from collections import Counter
import csv
import os
from pathlib import Path
import re
import shlex
import subprocess


def audit(stage, work, clean):
    fields = ['file', 'line', 'class', 'was', 'became']
    with Path('mutation-survivors.tsv').open() as stream:
        notes = list(csv.DictReader(stream, delimiter='\t'))
    assert notes and all(row['reason'].strip() for row in notes)
    def key(row):
        return tuple(row[k] for k in fields)
    env = dict(os.environ, WEB_MUTATE=str(Path('oracle/mutate.py').resolve()))
    command = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$WEB_MUTATE"'
    for path in sorted(Path('embed').glob('*.lsrk')):
        out = work/(path.stem+'.tsv')
        cmd = ['kmutate', str(path), '--root', 'embed', '--max', '1000', '--jobs', '1',
               '--seed', '1212', '--timeout', '90', '--out', str(out), '--run', command]
        stage['commands'].append(clean('WEB_MUTATE=$WEB/oracle/mutate.py '+shlex.join(cmd)))
        p = subprocess.run(cmd, env=env, capture_output=True, text=True)
        log = p.stdout+p.stderr
        print(log[-1200:], flush=True)
        (work/(path.stem+'.log')).write_text(log)
        match = re.search(r'(\d+) possible faults, trying (\d+); unchanged copy passed', log)
        if p.returncode not in (0, 1) or not match:
            raise RuntimeError(log[-2000:])
        with out.open() as stream:
            rows = list(csv.DictReader(stream, delimiter='\t'))
        assert len(rows) == int(match[1]) == int(match[2]) and rows
        counts = Counter(r['result'] for r in rows)
        stage[path.name] = dict(counts)
        assert not counts.keys() - {'SURVIVED', 'refused'}, counts
        unresolved = Counter(key(r) for r in rows if r['result'] == 'SURVIVED')
        reviewed = Counter(key(r) for r in notes if r['file'] == path.name)
        if unresolved != reviewed:
            raise RuntimeError(f'Unreviewed {unresolved-reviewed}, obsolete {reviewed-unresolved}')
