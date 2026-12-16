"""Preserve original inputs separately from file-local Update 7 sweeps."""
from pathlib import Path
from hashlib import sha256
import os,sys,subprocess,json,csv

def digest(path):
    return sha256(Path(path).read_bytes()).hexdigest()

files=set(Path('modules').read_text().split()+['stage.lsrk','owner.lsrk','types.lsrk'])
baseline=json.loads(Path('oracle/mutation-sample.json').read_text())
compiler=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()
assert os.environ['K_PIN'] in compiler
def fingerprint(name):
    paths=['oracle/fast.sh','oracle/mutations.sh','oracle/mutation_record.py']
    if name in ('owner.lsrk','types.lsrk'):
        paths+=['owner.lsrk','types.lsrk','scale.lsrk','schedule.lsrk','payload.lsrk',
                'oracle/store.sh','oracle/store.rs','oracle/owner_test.lsrk']
    elif name=='blend.lsrk':
        paths+=['blend.lsrk','oracle/blend_test.lsrk']
    else:
        raise ValueError(name)
    paths+=sorted(str(p) for p in Path('vendor').rglob('*') if p.is_file())
    return dict(laser=compiler,sha256={p:digest(p) for p in paths})
def capture(file):
    root=Path(os.environ['TMPDIR'])
    stamp=fingerprint(file)
    seal=root/(file+'.json')
    if sys.argv[1]=='start':
        seal.write_text(json.dumps(stamp))
        return
    assert json.loads(seal.read_text())==stamp
    rows=list(csv.DictReader((root/(file+'.tsv')).read_text().splitlines(),delimiter='\t'))
    assert all(r['result'] in ('refused','SURVIVED') for r in rows)
    record=dict(inputs=stamp,seed=7,maximum=40,runs=rows)
    Path('oracle/sweep-'+file+'.json').write_text(json.dumps(record,indent=2)+'\n')
if len(sys.argv)>1:
    capture(sys.argv[2])
    sys.exit()
current={}
previous=[]
for f in sorted(files):
    record=Path('oracle/sweep-'+f+'.json')
    if not record.exists():
        # Historical only. Never add these results to the current sweep count.
        old=baseline['inputs']['sha256']
        assert f in baseline['runs']
        for p in [f,'oracle/private.lsrk','oracle/vectors','oracle/replay.py']:
            assert old[p]==digest(p),p
        previous.append(f)
        continue
    data=json.loads(record.read_text())
    assert data['inputs']==fingerprint(f),f
    accepted=[r for r in data['runs'] if r['result']=='SURVIVED']
    assert all(r.get('equivalent') for r in accepted),accepted
    assert all(r['result']=='refused' or r in accepted for r in data['runs'])
    current[f]=dict(refused=len(data['runs'])-len(accepted),equivalent=len(accepted))
print(json.dumps(dict(current=current,historical_only=dict(
    record='oracle/mutation-sample.json',laser=baseline['inputs']['laser'],
    files=previous,refused=sum(len(baseline['runs'][f]) for f in previous)))))
