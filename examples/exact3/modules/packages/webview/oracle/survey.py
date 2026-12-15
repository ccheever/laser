"""Check one disposable source tree per kmutate edit against the vectors."""
import csv
import json
import os
from pathlib import Path
import subprocess


def rows(path):
    with path.open() as file:
        return list(csv.DictReader(file, delimiter='\t', quoting=csv.QUOTE_NONE))


def key(row):
    return tuple(row[k] for k in ['file', 'line', 'was', 'became'])


def summarize(directory):
    expected = {key(r) for r in rows(Path('mutation-survivors.tsv')) if r['reason'] and r['source'] == 'kmutate'}
    summary = {}
    observed = set()
    for src in sorted(Path('.').glob('*.lsrk')):
        changes = rows(directory / src.with_suffix('.tsv'))
        hits = [r for r in changes if r['result'] == 'SURVIVED']
        observed.update(map(key, hits))
        refused = sum(r['result'] == 'refused' for r in changes)
        summary[src.name] = dict(seeded=len(changes), refused=refused, survived=len(hits))
        assert refused + len(hits) == len(changes)
    if observed != expected:
        raise RuntimeError(f'unexplained {observed-expected}, obsolete {expected-observed}')
    report = dict(command='./check.sh survey', seed=1, max_per_file=40,
                  build='native --dev --lean', files=summary)
    output = json.dumps(report, indent=2)
    print(output)
    (directory/'survey.json').write_text(output+'\n')


if __name__ == '__main__':
    d = Path(os.environ['TMPDIR']) / 'survey'
    d.mkdir(exist_ok=True)
    replay = 'python3 -B oracle/replay.py'
    if 'WV_SHELL_ENV' in os.environ:
        replay = '. "$WV_SHELL_ENV" && '+replay
    for src in sorted(Path('.').glob('*.lsrk')):
        table = d / src.with_suffix('.tsv')
        table.unlink(missing_ok=True)
        p = subprocess.run(['kmutate', src, '--root', Path.cwd(), '--run', replay,
                            '--jobs', '4', '--seed', '1', '--max', '40', '--out', table])
        if not table.exists():
            raise RuntimeError(f'no report for {src} (status {p.returncode})')
    summarize(d)
