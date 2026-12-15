"""Repeat the same survey on a fresh copy for every candidate."""
import csv
import os
import subprocess
from pathlib import Path


def survey(work):
    def read(path):
        with path.open() as source:
            return list(csv.DictReader(source, delimiter='\t'))

    def key(row):
        return tuple(row[k] for k in ('file', 'line', 'was', 'became'))

    allowed = {key(r): r['reason'] for r in read(Path('mutation-survivors.tsv'))}
    results = {}
    unexpected = []
    child = dict(os.environ, HW_SOURCE=str(Path.cwd()))
    for src in sorted(Path('.').glob('*.lsrk')):
        out = work / (src.stem + '.tsv')
        args = ['kmutate', src.name, '--root', '.', '--run', './oracle/fault.sh ' + src.name,
                '--max', '10', '--seed', '731', '--timeout', '60', '--out', str(out)]
        if out.exists():
            out.unlink()
        result = subprocess.run(args, env=child, text=True, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT)
        print(result.stdout, flush=True)
        (work / (src.stem + '.mutations')).write_text(result.stdout)
        if not out.exists():
            raise RuntimeError(args)
        rows = read(out)
        assert len(rows) == 10 and '0 timed out' in result.stdout, result.stdout
        refused = sum(r['result'] == 'refused' for r in rows)
        equivalent = []
        for row in rows:
            if row['result'] == 'refused':
                continue
            if row['result'] == 'SURVIVED' and key(row) in allowed:
                equivalent.append(allowed[key(row)])
            else:
                unexpected.append(row)
        results[src.name] = dict(command=' '.join(args[:-1] + ['$WORK/' + out.name]),
                                 seeded=len(rows), refused=refused, equivalent=equivalent)
    if unexpected:
        raise RuntimeError(unexpected)
    return results
