"""Keep each implementation and its sampled mutation evidence together."""
import csv
from pathlib import Path as P
import hashlib,json,os
from sweep import fingerprint

def manifest():
    paths=[P('oracle/'+x) for x in ('sweep.py','stage.py','refusals.py','vectors.jsonl','wasm.mjs')]
    paths+=list(P('vendor').rglob('*'))+list(P('oracle/mutations').glob('*.tsv'))
    return dict(pin=os.environ['K_PIN'],sha256={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths) if p.is_file()})


def current():
    paths=[P('oracle/'+x) for x in ('tuple_test.py','tuple_wasm.mjs','tuples.jsonl','float_test.py','floats.jsonl','inject.py','edges.py','mutations/shadow.original')]
    paths+=list(P('.').glob('*.lsrk'))+list(P('oracle/tuple_mutations').glob('*.tsv'))+[P('sources.txt')]
    record=manifest()
    record['sha256'].update({str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)})
    return record

def original_inputs():
    # The two old whole-root samples included the previous shadow code.
    # Reconstruct their original join, keeping its hashes and compiler pin.
    import tempfile
    root=P.cwd()
    with tempfile.TemporaryDirectory() as tmp:
        d=P(tmp)
        for p in [*root.glob('*.lsrk'),root/'sources.txt',root/'oracle',root/'vendor']:
            (d/p.name).symlink_to(root/'oracle/mutations/shadow.original' if p.name=='shadow.lsrk' else p)
        try:
            os.chdir(d)
            for stamp in P('oracle/mutations').glob('*.sha256'):
                assert stamp.read_text().strip()==fingerprint(stamp.stem),stamp
        finally:os.chdir(root)

def assets():
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(P('assets').glob('*')) if p.is_file() and p.name!='inputs.json'}
def uses():
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(P('uses').glob('*')) if p.is_file() and p.name!='inputs.json'}
def relocation():
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(P('relocation').rglob('*')) if p.is_file() and p.name!='inputs.json'}
def audit():
    assert relocation()==json.loads(P('relocation/inputs.json').read_text())
    assert uses()==json.loads(P('uses/inputs.json').read_text())
    assert assets()==json.loads(P('assets/inputs.json').read_text())
    original_inputs()
    assert current()==json.loads(P('oracle/tuple_mutations/inputs.json').read_text()),'mutation inputs changed'

    assert json.loads(P('oracle/mutations/inputs.json').read_text())==manifest(),'check mutation inputs and pin'
    modules=[P(f).stem for f in P('sources.txt').read_text().splitlines()
             if 'fn ' in P(f).read_text()]
    modules+=['relocate','query','tuples','tuple_index','asset_plan']
    results={}
    alive=set()
    for name in modules:
        path=P('oracle/mutations')/(name+'.tsv')
        if name in ('shadow','tuple_index','tuples'):path=P('oracle/tuple_mutations')/path.name
        if name=='asset_plan':path=P('assets/plan.tsv')
        if name=='query':path=P('uses/query.tsv')
        if name=='relocate':path=P('relocation/relocate.tsv')
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        assert len(rows)==(16 if name=="tuple_index" else 40)
        assert all(r['result'] in ('refused','SURVIVED') for r in rows)
        refused=sum(r['result']=='refused' for r in rows)
        results[name]=dict(seeded=len(rows),refused=refused,survived=len(rows)-refused)
        for row in rows:
            if row['result']=='SURVIVED':
                alive.add(tuple(row[k] for k in ('file','line','was','became')))
    notes=list(csv.reader(P('mutation-survivors.tsv').open(),delimiter='\t'))[1:]
    documented={tuple(r[:4]) for r in notes if len(r)==5 and r[4]}
    assert documented==alive,(alive-documented,documented-alive)
    return dict(pin=os.environ['K_PIN'],hashes=['oracle/mutations/inputs.json','oracle/tuple_mutations/inputs.json','assets/inputs.json','uses/inputs.json','relocation/inputs.json'],
                changed="kmutate NAME.lsrk --root . --max 40 --jobs 2 --fast 'python3 -B oracle/TEST.py fast' --run 'python3 -B oracle/TEST.py' --out oracle/tuple_mutations/NAME.tsv",
                command="kmutate NAME.lsrk --root . --max 40 --jobs 2 --run 'python3 -B oracle/sweep.py run NAME' --out oracle/mutations/NAME.tsv",
                modules=results,seeded=sum(r['seeded'] for r in results.values()),refused=sum(r['refused'] for r in results.values()),
                survivors=sum(r['survived'] for r in results.values()),review='mutation-survivors.tsv')
