"""Bind a sweep to every probe input. Only unchanged trials can be reused."""
import csv, hashlib, json, os
from collections import Counter
from assembly import group, here, lower, library
from audit import changes

def digest(data):
    return hashlib.sha256(data).hexdigest()

def inputs(work):
    base,source=library(work)
    paths=[group/'sources.txt',group/'mutation-survivors.tsv',*group.glob('*.lsrk'),
           *(group/'vendor').rglob('*.lsrk'),lower/'types.lsrk',lower/'oracle/join.py',
           *(here/name for name in ('deps.txt','probe.py','audit.py','assembly.py','mutate.py',
                                    'sweep.py','tests.lsrk','vectors.tsv'))]
    return dict(compiler=os.environ['K_PIN'],base=base,joined=digest(source.encode()),
                files={str(p.relative_to(lower)):digest(p.read_bytes()) for p in paths})

def summarize(table):
    with table.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    with (group/'mutation-survivors.tsv').open() as f:
        equivalents=list(csv.DictReader(f,delimiter='\t'))
    assert Counter(row['file'] for row in rows)=={p.name:6 for p in group.glob('*.lsrk')}
    refused=0
    for row in rows:
        assert row['compiler']==os.environ['K_PIN'] and row['seed']=='2401'
        line=(group/row['file']).read_text().splitlines()[int(row['line'])-1].strip()
        assert line==row['source'].strip(),row
        if row['result']=='refused':
            refused+=1
        else:
            assert row['result']=='SURVIVED' and any(
                e['reason'].strip() and all(row[k]==e[k] for k in ('file','line','was','became'))
                for e in equivalents),row
    return dict(sha256=digest(table.read_bytes()),refused=refused,equivalent=len(rows)-refused)

def verify(work):
    report=json.loads((here/'sweep.json').read_text())
    assert report['inputs']==inputs(work),'Mutation inputs changed. Run ./check.sh mutate'
    result=summarize(here/'kmutate.tsv')
    assert result==report['results'] and report['audit']==list(changes),'Mutation results changed'
    return dict(command='./check.sh mutate',verified_record=report['inputs']['compiler'],
                manifest=digest((here/'sweep.json').read_bytes()),audit=report['audit'],**result)
