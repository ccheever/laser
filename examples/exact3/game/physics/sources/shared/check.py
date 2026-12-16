"""Verify the sampled inputs and run each exported graph without a Rust tree."""
from collections import Counter
from pathlib import Path
import csv,hashlib,json,os,sys
from replay import run
from guard import guard
from corner import corner
from bridge import bridge

root=Path(__file__).resolve().parent
modules=('ground','paths','saved','faces')
folder=root/'sample'

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def signature(module):
    files={module+'.lsrk','check_'+module+'.lsrk','replay.py','suite.js'}
    if module in ('paths','saved'): files.add('ground.lsrk')
    if module=='saved': files.update(['guard.js','guard.py'])
    if module=='faces': files.update(['corner.js','corner.py'])
    return dict(compiler=os.environ['K_PIN'],files={p:sha(root/p) for p in sorted(files)},
        sample=sha(folder/(module+'.tsv')))

def receipts():
    expected=json.loads((folder/'inputs.json').read_text())
    survivors={}
    with (root.parent/'mutation-survivors.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            if row['file'].startswith('shared/'):
                assert row['equivalence']
                survivors[(row['file'][7:],row['line'],row['mutation'])]=row['equivalence']
    summary={}
    for m in modules:
        assert signature(m)==expected[m], 'stale shared mutation receipt for '+m
        with (folder/(m+'.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert 0<len(rows)<=40
        for r in rows:
            assert r['file']==m+'.lsrk' and r['result'] in ('refused','SURVIVED')
            if r['result']=='SURVIVED':
                survivors.pop((r['file'],r['line'],r['was']+' to '+r['became']))
        summary[m]=dict(Counter(r['result'] for r in rows))
    assert not survivors
    return dict(sha256=sha(folder/'inputs.json'),samples=summary)

if __name__=='__main__':
    if sys.argv[1:]==['--record']:
        (folder/'inputs.json').write_text(json.dumps({m:signature(m) for m in modules},indent=2)+'\n')
    else:
        assert not sys.argv[1:]
        checks=receipts()
        reports={m:run(m) for m in modules}
        guard()
        corner()
        consumer=bridge()
        print(json.dumps(dict(compiler=os.environ['K_PIN'],tests=reports,consumer=consumer,
            passed=sum(map(len,reports.values()))+len(consumer['tests']),
            engines=['native-o3','native-asan-ubsan','pilot','node-wasm'],
            checked_contracts=['ps_ground_map_rows','ps_faces_ghost'],sweeps=checks)))
