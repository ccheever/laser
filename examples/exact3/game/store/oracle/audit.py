"""Seed changes with kmutate in an isolated copy of the store crate."""
import csv
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys


def known():
    path = Path('mutation-survivors.tsv')
    if not path.exists():
        return set()
    with path.open() as f:
        return {tuple(row[:4]) for row in list(csv.reader(f, delimiter='\t'))[1:] if row[4]}


def audit(files):
    lane = Path(os.environ['LANE_ROOT'])
    scratch = lane/'scratch/store-mutations'
    scratch.mkdir(exist_ok=True)
    os.environ['TMPDIR'] = str(scratch)
    notes = known()
    summaries = []
    unknown = []
    for file in files:
        path = Path(file)
        assert path.is_file() and path.suffix == '.lsrk' and not path.is_absolute()
        assert path.resolve().is_relative_to(Path.cwd())
        target = scratch/(str(path.with_suffix('')).replace('/', '_')+'.tsv')
        cmd = 'python3 -B oracle/mutation.py ' + shlex.quote(file)
        if (lane/'lane-env.sh').is_file():
            cmd = 'source "$LANE_ROOT/lane-env.sh" && ' + cmd
        args = ['kmutate', file, '--root', str(Path.cwd()), '--run', cmd, '--jobs', '1',
                '--timeout', '140' if file.startswith('shared/core/') else '45', '--seed', '1', '--max', '40', '--out', str(target)]
        target.unlink(missing_ok=True)
        result = subprocess.run(args)
        if not target.exists():
            raise RuntimeError(f'no results for {file}, kmutate status {result.returncode}')
        with target.open() as f:
            rows = list(csv.DictReader(f, delimiter='\t'))
        refused = 0
        for row in rows:
            pair = tuple(row[k] for k in ('file', 'line', 'was', 'became'))
            if row['result'] == 'refused':
                refused += 1
            elif row['result'] != 'SURVIVED' or pair not in notes:
                unknown.append(row)
        summaries.append(dict(file=file, seeded=len(rows), refused=refused, status=result.returncode))
        (scratch/'summary.json').write_text(json.dumps(summaries, indent=2)+'\n')
    if unknown:
        print(json.dumps(unknown, indent=2))
        raise SystemExit(1)


def implementations():
    for path in sorted(Path('shared').rglob('*.lsrk')):
        # Pure declarations have no operation to mutate. records.stage checks every byte.
        if path != Path('shared/groups/fields.lsrk') and not path.name.endswith('_test.lsrk'):
            yield str(path)
    with Path('GROUPS.tsv').open() as f:
        for row in csv.DictReader(f, delimiter='\t'):
            group = Path(row['group'])
            for path in sorted(group.rglob('*.lsrk')):
                if 'oracle' not in path.parts:
                    yield str(path)


if __name__ == '__main__':
    from dependencies import verify_snapshots
    verify_snapshots()
    paths = sys.argv[1:]
    if paths == ['--all']:
        paths = list(implementations())
    audit(paths or sorted(map(str, Path('base').rglob('*.lsrk'))))
