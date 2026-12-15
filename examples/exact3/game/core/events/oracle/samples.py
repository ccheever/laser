"""Reproduce the default kmutate samples from fresh copies of game/core."""
import csv
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
modules = tuple(Path(f).stem for f in (root/'join').read_text().splitlines()) + ('commands',)


def rows(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter='\t'))


def key(row):
    return (Path(row['file']).name, row['line'], row['was'], row['became'])


def check(directory):
    allowed = rows(root/'mutation-survivors.tsv')
    assert all(r['reason'].strip() for r in allowed)
    survivors = []
    results = {}
    for module in modules:
        samples = rows(directory/(module+'.tsv'))
        assert len(samples) == 40
        source = (root/(module+'.lsrk')).read_text().splitlines()
        for row in samples:
            assert row['file'] == 'events/'+module+'.lsrk'
            assert source[int(row['line'])-1].strip() == row['source']
            assert row['result'] in ('refused', 'SURVIVED'), row
            if row['result'] == 'SURVIVED':
                survivors.append(key(row))
        refused = sum(r['result']=='refused' for r in samples)
        results[module] = dict(seeded=len(samples), refused=refused, survived=len(samples)-refused)
    # The ledger covers every survivor of the full runs; a sample sees some.
    assert set(survivors) <= set(map(key, allowed)), sorted(set(survivors)-set(map(key, allowed)))
    return dict(files=results, survivors=allowed, timed_out=0, seed=1)


if __name__ == '__main__':
    out = Path(sys.argv[1]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    workers = sys.argv[2] if len(sys.argv)>2 else '2'
    for module in modules:
        dest = out/(module+'.tsv')
        dest.unlink(missing_ok=True)
        cmd = ['kmutate', module+'.lsrk', '--root', '..', '--run',
               'python3 events/oracle/mutate.py '+module, '--jobs', workers, '--out', str(dest)]
        # A survivor is accepted only if it matches the reviewed ledger below.
        result = subprocess.run(cmd, cwd=root)
        if result.returncode and not (result.returncode == 1 and dest.exists()
                                      and any(r['result']=='SURVIVED' for r in rows(dest))):
            result.check_returncode()
    print(check(out))
