"""Reuse a reviewed per-module sample only while its inputs match."""
import csv
import hashlib
import os
from pathlib import Path
from join import modules

FIELDS = ['file','sha256','seeded','refused','equivalent','pin','inputs_sha256']


def inputs(source):
    digest = hashlib.sha256()
    # These are the common vector corpus and its replay, plus this
    # module's own direct tests and the types it imports.
    paths = [Path('oracle') / name for name in
             ('private.lsrk','vectors.tsv','decisions.py','replay.py','views.py','store.py','headers.py','wasm.cjs')]
    tests = Path('oracle/tests')/source.name
    if source.name=="work.lsrk":
        paths.append(Path("oracle/packed.lsrk"))
    if tests.exists():
        paths.append(tests)
    if 'from "types.lsrk"' in source.read_text():
        paths.append(Path('types.lsrk'))
    for path in paths:
        digest.update(str(path).encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()


def reviewed():
    with open('mutation-results.tsv') as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    assert [r['file'] for r in rows] == [p.name for p in modules()]
    return {r['file']:r for r in rows}


def survivors():
    with open('mutation-survivors.tsv') as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert all(r['file'] in {p.name for p in modules()} and r['reason'].strip() for r in rows)
    return rows


def report(source, path, expected):
    with path.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert rows and all(r['file']==source.name for r in rows)
    code=source.read_text().splitlines()
    for r in rows:
        assert code[int(r['line'])-1].strip()==r['source'].strip(),r
        assert r['result'] in ('refused','SURVIVED'),r
    key=lambda r:(r['line'],r['was'],r['became'])
    actual=sorted(key(r) for r in rows if r['result']=='SURVIVED')
    assert actual==sorted(key(r) for r in expected), (source,actual,expected)
    return dict(file=source.name,sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
                seeded=str(len(rows)),refused=str(len(rows)-len(actual)),equivalent=str(len(actual)),
                pin=os.environ['K_PIN'],inputs_sha256=inputs(source))


def audit(work,run):
    folder=work/'mutations'
    folder.mkdir(exist_ok=True)
    gold=reviewed()
    reasons=survivors()
    force=set(os.environ.get('AD_RESAMPLE','').split())
    assert force<=set(gold),force-set(gold)
    counts,provenance={},{}
    with (folder/'mutation-results.tsv').open('w') as dest:
        writer=csv.DictWriter(dest,fieldnames=FIELDS,delimiter='\t',lineterminator='\n')
        writer.writeheader()
        for source in modules():
            name=source.name
            row=gold[name]
            expected=[r for r in reasons if r['file']==name]
            fresh=(name in force or row['sha256']!=hashlib.sha256(source.read_bytes()).hexdigest()
                   or row['inputs_sha256']!=inputs(source))
            if fresh:
                out=folder/(source.stem+'.tsv')
                out.unlink(missing_ok=True)
                log=run('kmutate',source,'--root','.', '--run','python3 -B oracle/mutate.py',
                        '--seed','1','--jobs','4','--out',out,cwd=Path.cwd(),sample=True)
                (folder/(source.stem+'.log')).write_text(log)
                row=report(source,out,expected)
            assert len(row['pin'])==40 and int(row['equivalent'])==len(expected)
            assert int(row['seeded'])==int(row['refused'])+len(expected)>0
            writer.writerow(row)
            counts[name]={k:int(row[k]) for k in ('seeded','refused','equivalent')}
            provenance[name]=dict(compiler=row['pin'],ran=fresh,inputs_sha256=row['inputs_sha256'])
            print(name,'sampled' if fresh else 'retained',row['pin'],counts[name],flush=True)
    assert (folder/'mutation-results.tsv').read_bytes()==Path('mutation-results.tsv').read_bytes()
    return counts,provenance
