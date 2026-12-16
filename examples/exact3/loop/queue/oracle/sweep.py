import os, subprocess, json, hashlib, csv, sys, tempfile
from pathlib import Path

root=Path.cwd()
shared=root.parent
folder=root/'oracle/sweep'
def hashes():
    paths=[Path(p) for p in Path('order').read_text().splitlines()]
    paths+=sorted(Path('vendor').rglob('*.lsrk'))
    paths+=[Path(p) for p in ('order','check.sh','oracle/check.py','oracle/traces.py',
        'oracle/fixtures.py','oracle/wasm.js','oracle/private.lsrk','../types.lsrk','../shared/tree_digest.lsrk')]
    paths+=sorted(Path('oracle').glob('*.jsonl'))
    paths+=list(map(Path,['oracle/payload.lsrk','oracle/sweep.py']))
    return dict(compiler=os.environ['K_PIN'],files={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths})

def check():
    result={}
    def key(row):
        return tuple(row[f] for f in ['file','line','was','became'])
    exceptions=list(csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t'))
    assert all(r['reason'].strip() for r in exceptions)
    observed=[]
    # Keep the eight pre-existing results only with the actual code,
    # shared inputs and original harness on which they were measured.
    old=json.loads((folder/'hashes.json').read_text())
    legacy=(folder/'order').read_text().splitlines()
    assert old['compiler']==os.environ['K_PIN']
    for file,digest in old['files'].items():
        src=folder/Path(file).name if file in ('oracle/check.py','order') else Path(file)
        assert hashlib.sha256(src.read_bytes()).hexdigest()==digest,file
    current=hashes()
    for name in Path('order').read_text().splitlines():
        if name not in legacy or (folder/(name+'.json')).exists():
            assert json.loads((folder/(name+'.json')).read_text())==current,name
        rows=list(csv.DictReader((folder/(name+'.tsv')).open(),delimiter='\t'))
        assert rows and all(r['result'] in ['refused','SURVIVED'] for r in rows)
        observed.extend(key(r) for r in rows if r['result']=='SURVIVED')
        result[name]=dict(total=len(rows),refused=sum(r['result']=='refused' for r in rows))
    assert sorted(observed)==sorted(map(key,exceptions)),observed
    return result

if __name__=='__main__':
    folder.mkdir(exist_ok=True)
    for name in sys.argv[1:] or ['payload.lsrk']:
        assert name in Path('order').read_text().splitlines()
        fast='payload-fast' if name=='payload.lsrk' else 'fault'
        cmd=['kmutate',name,'--root','.','--fast','bash check.sh '+fast,
            '--run','bash check.sh fault','--max','40','--jobs','2',
            '--timeout','120','--seed','41','--out',str(folder/(name+'.tsv'))]
        print(' '.join(cmd),flush=True)
        r=subprocess.run(cmd,env=dict(os.environ,QUEUE_SHARED=str(shared)))
        if r.returncode:
            assert 'SURVIVED' in (folder/(name+'.tsv')).read_text()
        (folder/(name+'.json')).write_text(json.dumps(hashes(),indent=2)+'\n')
