"""Run the per-file kmutate sample against the portable replay suite."""
import csv
import hashlib
from pathlib import Path


def summarize(paths):
    lines = ['file\tsha256\tseeded\trefused\tequivalent']
    reviewed = Path('mutation-survivors.tsv')
    with reviewed.open() as f:
        allowed = sorted((r['file'], r['line'], r['was'], r['became'])
                         for r in csv.DictReader(f, delimiter='\t') if r['reason'])
    observed = []
    for source in sorted(Path('.').glob('*.lsrk')):
        with paths[source.stem].open() as f:
            rows = list(csv.DictReader(f, delimiter='\t'))
        assert rows and all(r['file']==source.name for r in rows)
        code = source.read_text().splitlines()
        for r in rows:
            assert code[int(r['line'])-1].strip() == r['source'].strip(), r
            if r['result']=='SURVIVED':
                observed.append((r['file'], r['line'], r['was'], r['became']))
            else:
                assert r['result']=='refused', r
        n = sum(r['result']=='refused' for r in rows)
        sha = hashlib.sha256(source.read_bytes()).hexdigest()
        lines.append(f'{source}\t{sha}\t{len(rows)}\t{n}\t{len(rows)-n}')
    assert sorted(observed)==allowed, (observed, allowed)
    return '\n'.join(lines)+'\n'


def audit(work,run):
    folder = work/'mutations'
    folder.mkdir(exist_ok=True)
    paths = {}
    for source in sorted(Path('.').glob('*.lsrk')):
        out = folder/(source.stem+'.tsv')
        out.unlink(missing_ok=True)
        log = run('kmutate',source,'--root','.', '--run','python3 -B oracle/mutate.py',
                  '--seed','1','--jobs','4','--out',out,cwd=Path.cwd(),sample=True)
        (folder/(source.stem+'.log')).write_text(log)
        assert out.is_file(), source
        paths[source.stem] = out
    actual = summarize(paths)
    (folder/'mutation-results.tsv').write_text(actual)
    print(actual,flush=True)
    assert actual==Path('mutation-results.tsv').read_text()
    return {r['file']:{k:int(r[k]) for k in ('seeded','refused','equivalent')}
            for r in csv.DictReader(actual.splitlines(),delimiter='\t')}
