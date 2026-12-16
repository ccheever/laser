"""One cheap Wasm replay before the three-arm owner tests."""
import csv,hashlib,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
import owner_cases

def stage(d):
    (d/'oracle').mkdir()
    for name in ['rows','escapes','format','shape','observation','record','owner','decode']:
        shutil.copy(name+'.lsrk',d)
    for name in ['owner_cases.py','owner_sweep.py','owner.lsrk','execution.jsonl','replay.py']:
        shutil.copy('oracle/'+name,d/'oracle')
    shutil.copy('../types.lsrk',d)
    for name in ['text','digest']:
        shutil.copy('vendor/base/'+name+'.lsrk',d)

def source():
    parts=[Path(x+'.lsrk').read_text() for x in ['rows','escapes','format','shape','observation','record','owner']]
    parts.append(Path('decode.lsrk').read_text().split('from "digest.lsrk"')[1].split('fn lo_defects_slot')[0].split('\n',1)[1])
    lines='\n'.join(parts).splitlines()
    tests=list(owner_cases.tests())
    Path('case.lsrk').write_text('\n'.join(['from "digest.lsrk" import base_sha256']+
        [l for l in lines if l.startswith('from ')]+[l for l in lines if not l.startswith('from ')]+tests))
    return [t.split('fn ')[1].split('(')[0] for t in tests]

def fault(fast):
    names=source()
    if fast:
        p=subprocess.run([os.environ['LASER'],'build','case.lsrk','--dev','--lean','--target=wasm32','-o','case.wasm','--json'],stdout=subprocess.PIPE)
        if p.returncode: print(p.stdout.decode()[-800:]);sys.exit(1)
        assert json.loads(p.stdout)['ok']
        sub=subprocess.run(['node','-e','''
const a=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('case.wasm'))).exports
const ptr=a.memory.grow(1)*65536
const d=new DataView(a.memory.buffer)
for(const name of process.argv.slice(1)) {
    d.setUint32(ptr,0,true)
    if(a["laser_"+name](ptr)!==0 || d.getUint8(ptr)!==1) throw Error(name)
}
''',*names])
        sys.exit(sub.returncode)
    p=subprocess.run([os.environ['LASER'],'test','case.lsrk','--json'],stdout=subprocess.PIPE)
    j=json.loads(p.stdout)
    if p.returncode: print(str(j.get('failures',j))[-850:]);sys.exit(1)
    assert j['ok'] and j['passed']==len(names)>0 and j['entry_errors']==0 and len(j['arms'])==3
    assert [x['status'] for x in j['entries']]==['complete']

def check():
    cmd=['kmutate','owner.lsrk','--root','.','--fast','python3 -B oracle/owner_sweep.py fast',
         '--run','python3 -B oracle/owner_sweep.py test','--max','40','--jobs','2','--timeout','240','--out','result.tsv']
    with tempfile.TemporaryDirectory() as tmp:
        d=Path(tmp)
        stage(d)
        inputs={str(p.relative_to(d)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(d.rglob('*')) if p.is_file()}
        inputs['compiler']=os.environ['K_PIN']
        key=hashlib.sha256(json.dumps(inputs,sort_keys=True).encode()).hexdigest()
        path=Path('oracle/owner.tsv')
        cache=path.with_suffix('.sha256')
        if not cache.exists() or cache.read_text().strip()!=key:
            p=subprocess.run(cmd,cwd=d)
            assert p.returncode in (0,1)
            shutil.copy(d/'result.tsv',path)
            cache.write_text(key+'\n')
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
        return dict(command=cmd,total=len(rows),refused=sum(r['result']=='refused' for r in rows),hash=key,inputs=inputs)

if __name__=='__main__':
    if len(sys.argv)>1: fault(sys.argv[1]=='fast')
    else: print(check())
