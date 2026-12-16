"""Mutation trials run only the selected fixture's committed replay."""
from pathlib import Path
import csv,hashlib,json,os,subprocess,sys
here=Path(__file__).resolve().parent

def trial(name,full):
    code=Path(os.environ['WINDOWS_FIXED']).read_text().replace('// INSERT',Path(name+'.lsrk').read_text())
    Path('unit.lsrk').write_text(code)
    laser=os.environ['LASER']
    if subprocess.call([laser,'build','unit.lsrk','--target=wasm32','--lean','--wasm-ld-arg','-zstack-size=2097152','-o','unit.wasm'],stdout=subprocess.DEVNULL): return 1
    try:
        if subprocess.call(['node',str(here.parents[1]/'oracle/wasm.js'),'unit.wasm',str(code.count('pub fn test_'))],timeout=10): return 1
    except subprocess.TimeoutExpired:
        return 1
    if full:
        return subprocess.call([laser,'test','unit.lsrk','--json','--pilot-fuel','60000000'])
    return 0

def unit(name):
    if name in ('edge','ios'):
        import hostcheck
        return hostcheck.source(name)+(hostcheck.folder/(name+'_tests.lsrk')).read_text()
    from probecheck import folder,source,replay
    cases=json.loads((folder/'cases.json').read_text())
    key={'motion':'main','round3':'third'}[name]
    k=source()
    if key=='main':
        for file in ('round3','round3_template'):
            p=folder/(file+'.lsrk')
            if p.exists(): k=k.replace(p.read_text(),'')
        k+=(folder/'bounds.lsrk').read_text()
    return k.rstrip()+'\n'+replay({key:cases[key]})

def verify(name,generate=False):
    folder=Path('oracle/host' if name in ('edge','ios') else 'oracle/probes')
    src=folder/(name+'.lsrk')
    code=unit(name)
    digest=hashlib.sha256(os.environ['K_PIN'].encode())
    digest.update(code.encode())
    for p in [Path(__file__),here.parents[1]/'oracle/wasm.js']:
        digest.update(p.read_bytes())
    for p in sorted((folder/'vendor').rglob('*.lsrk'))+sorted(Path('vendor/base').glob('*.lsrk')):
        digest.update(p.read_bytes())
    if name=='edge': digest.update(Path('../devices/values.lsrk').read_bytes())
    folder=folder/'mutations'
    folder.mkdir(exist_ok=True)
    path=folder/(name+'.tsv')
    proof=folder/(name+'.json')
    if generate:
        path.unlink(missing_ok=True)
        fixed=Path(os.environ['WINDOWS_WORK'])/(name+'.fixed')
        assert code.count(src.read_text().rstrip())==1
        fixed.write_text(code.replace(src.read_text().rstrip(),'// INSERT'))
        fast='python3 -B "$WINDOWS_SWEEP" trial '+name
        cmd=['kmutate',src.name,'--root','.','--max','40','--jobs','2','--fast',fast,'--run',fast+' full','--out',str(path.resolve())]
        result=subprocess.run(cmd,cwd=src.parent,env=dict(os.environ,WINDOWS_FIXED=str(fixed),WINDOWS_SWEEP=str(Path(__file__).resolve())))
        assert path.exists() and result.returncode in (0,1)
    rows=list(csv.DictReader(path.open(),delimiter='\t',quoting=csv.QUOTE_NONE))
    assert 0<len(rows)<=40
    survivors=folder/(name+'.equivalent.tsv')
    reasons={}
    if survivors.exists():
        for item in csv.DictReader(survivors.open(),delimiter='\t'):
            reasons[tuple(item[k] for k in ('line','was','became'))]=item['reason']
    observed=set()
    equivalent=0
    for row in rows:
        assert row['file']==src.name and row['source'].strip()==src.read_text().splitlines()[int(row['line'])-1].strip()
        if row['result']=='refused': continue
        key=tuple(row[k] for k in ('line','was','became'))
        assert row['result']=='SURVIVED' and reasons.get(key),row
        observed.add(key)
        equivalent+=1
    assert observed==set(reasons)
    data=dict(pin=os.environ['K_PIN'],sha256=digest.hexdigest(),tsv=hashlib.sha256(path.read_bytes()).hexdigest(),seeded=len(rows),refused=len(rows)-equivalent,equivalent=equivalent)
    if generate: proof.write_text(json.dumps(data,indent=2)+'\n')
    assert data==json.loads(proof.read_text())
    return data

if __name__=='__main__':
    if sys.argv[1]=='trial': sys.exit(trial(sys.argv[2],len(sys.argv)>3))
    for n in sys.argv[1:]: print(verify(n,True))
