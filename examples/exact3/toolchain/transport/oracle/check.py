"""Read stock results, replay observed operation transcripts and test K-only state."""
import os,sys,json,hashlib,shutil,re,struct,subprocess,shlex,platform,tempfile
from pathlib import Path

root=Path.cwd()
src=root/'transport'
oracle=src/'oracle'
sys.path.insert(0,str(root/'oracle'))
from source import assemble
from sdk import sdk
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'xtc/transport'
mode=sys.argv[1] if len(sys.argv)>1 else 'full'
assert mode in ('build','harvest','full','mutate','replay')
if mode=='mutate':
    temp=tempfile.TemporaryDirectory(dir=work/'tmp')
    work=Path(temp.name)
laser=os.environ['LASER']
if sys.platform=='darwin':
    s=os.getenv('XTC_SDK') or sdk()
    if s:os.environ['SDKROOT']=str(s)
    print('transport SDK',Path(s).name if s else 'default',flush=True)
source=assemble(root,work,{'transport'})
sha=lambda b:hashlib.sha256(b).hexdigest()
report={'modules':{f:sha((work/f).read_bytes()) for f in re.findall(r'from "([^"]+)" import',source)},'host':platform.platform(),'compiler':os.environ['K_PIN'],'rust':os.environ['EXACT3_PIN'],
        'source_sha256':sha(source.encode()),'rungs':{str(i):{'commands':[]} for i in range(1,4)}}
def run(rung,args,refuse=False,directory=work,record=report['rungs']):
    args=list(map(str,args))
    result=subprocess.run(args,cwd=directory,capture_output=True,text=True)
    entry={'command':shlex.join(args),'exit':result.returncode}
    record[str(rung)]['commands'].append(entry)
    log=result.stdout+result.stderr
    if refuse and result.returncode and re.search(r'Error: transport assertion [1-9][0-9]*', log):
        entry['expected']=re.search(r'Error: (transport assertion [1-9][0-9]*)',log)[1]
    elif result.returncode or refuse:
        raise RuntimeError(entry['command']+'\n'+log[-2100:])
    return log

from emit import check_case
from reference import extract

def harvest():
    tree=Path(os.environ['RUST_TREE']).resolve()
    extract(tree,work)
    for name in ('main.rs','driver.rs','attempt.rs','settings.rs','roots.rs','bundle.rs','pem.rs','errors.rs','archives.rs','routes.rs','clock.rs','generated.rs','Cargo.lock'):
        shutil.copyfile(oracle/name,work/name)
    (work/'Cargo.toml').write_text((oracle/'Cargo.toml').read_text().replace('reference/',str(tree)+'/'))
    report['rustc']=run(2,['rustc','--version']).strip()
    run(2,['cargo','rustc','--offline','--locked','--release','--','-L',work,'-l','static=transport'])
    exe=target/'release/xtc-transport-oracle'
    results=[json.loads(row) for row in run(2,[exe,'generated']).splitlines()]
    assert [r['kind'] for r in results]==['label','origin','timeout','decode32','decode64','commit','headers','head','record','pem']
    assert all(r['ok']+r['refused']>=1_000_000 for r in results)
    report['rungs']['2']['generated']=results
    print(sum(r['ok']+r['refused'] for r in results),'generated transport comparisons',flush=True)
    return run(2,[exe]).encode()

def trial(rows,only=None):
    tests=[(1,'test_xtc_transport_private')] if only in (None,1) else []
    body='\n'+(oracle/'replay.lsrk').read_text()
    for i,row in enumerate(rows):
        if only is not None and only!=i+2:continue
        name=f'test_transport_{i}'
        body+=f'\npub fn {name}() -> bool:\n\tfacets no_gc, fuel\n\t{check_case(row)}\n'
        tests.append((i+2,name))
    body+='\n@export_abi\npub fn xtc_transport_tests() -> u32:\n\tfacets no_gc, fuel\n'
    for number,name in tests:body+=f'\tif not {name}(): return {number}\n'
    return body+'\treturn 0\n'

def wasm(code,refuse=False,directory=work,record=report['rungs']):
    (directory/'cases.lsrk').write_text(code)
    (directory/'run.js').write_text("""const {exports:m}=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('cases.wasm')))
m.memory.grow(1)
const p=m.__heap_base.value
const st=m.laser_xtc_transport_tests(p)
if(st)throw Error('trap '+st)
const failed=new DataView(m.memory.buffer).getUint32(p,true)
if(failed)throw Error('transport assertion '+failed)
""")
    run(1,[laser,'build','cases.lsrk','--release','--lean','--target=wasm32','-o','cases.wasm'],False,directory,record)
    run(2,['node','run.js'],refuse,directory,record)

def check():
    if mode not in ('mutate','replay'):
        run(1,[laser,'verify','xtc.lsrk','--lean'])
        log=run(1,[laser,'build','xtc.lsrk','--release','--lean','--static-lib','libtransport.a','--emit-abi','.'])
        a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        report['rungs']['1'].update(approved=a,residual=n-a)
        print('transport Lean',a,n-a,'residual',flush=True)
        if mode=='build':return
        data=harvest()
        if mode=='harvest':
            (oracle/'vectors.jsonl').write_bytes(data)
            return
        assert data==(oracle/'vectors.jsonl').read_bytes(),'transport transcript changed'
    raw=(oracle/'vectors.jsonl').read_bytes()
    rows=[json.loads(line) for line in raw.splitlines()]
    body=trial(rows)
    if mode=='mutate':
        wasm(source+body)
        return
    counts=report['rungs']['2']
    counts.update(vectors=len(rows),private_tests=1,sha256=sha(raw))
    (work/'cases.lsrk').write_text(source+body)
    log=run(2,[laser,'test','cases.lsrk'])
    assert f'{len(rows)+1}/{len(rows)+1} passed' in log,log[-500:]
    counts['three_arm']=len(rows)
    print('transport three arms',len(rows),'and one private protocol test',flush=True)
    if shutil.which('node') and shutil.which('wasm-ld'):
        wasm(source+body)
        counts['wasm32']=len(rows)
    else:
        counts['wasm_skip']='missing node or wasm-ld'
        if mode=='full':raise RuntimeError('Wasm mutation runner unavailable')
    if mode=='replay':return
    seeds=json.loads((oracle/'seeds.json').read_text())
    counts['refused']=0
    from concurrent.futures import ThreadPoolExecutor
    counts['seeds_sha256']=sha((oracle/'seeds.json').read_bytes())
    # Pin the assertion of an earlier full replay by its input digest.
    # Every ordinary, three-arm and kmutate replay still runs every case.
    # A targeted change with no prior observation runs the full replay.
    pinned=(oracle/'witnesses.json').read_bytes()
    witnesses=json.loads(pinned)
    ids={sha(row):n for n,row in enumerate(raw.splitlines(),2)}
    ids['private']=1
    counts['witnesses_sha256']=sha(pinned)
    keys=[sha(json.dumps(seed,separators=(',',':')).encode()) for seed in seeds]
    assert len(set(keys))==len(keys) and set(witnesses)<=set(keys)
    assert set(witnesses.values())<=set(ids)
    targets=[ids[witnesses[k]] if k in witnesses else None for k in keys]
    counts['targeted_assertions']=len(witnesses)
    def compare(item):
        index,(old,new)=item
        assert source.count(old)==1,old
        log={'1':{'commands':[]},'2':{'commands':[]}}
        try:
            with tempfile.TemporaryDirectory(dir=work) as tmp:
                folder=Path(tmp)
                for f in work.glob('*.lsrk'):
                    if f.name!='cases.lsrk':shutil.copyfile(f,folder/f.name)
                expected=targets[index]
                replay=body if expected is None else trial(rows,only=expected)
                wasm(source.replace(old,new)+replay,True,folder,log)
                if expected is not None:
                    cmd=log['2']['commands'][-1]
                    cmd['witness']=witnesses[keys[index]]
                    assert cmd['expected']==f'transport assertion {expected}',cmd
        except Exception as exc:
            return log,RuntimeError(f'seed {index} ({old!r}) failed: {exc}')
        return log,None
    workers=min(2,max(1,int(os.getenv('CARGO_BUILD_JOBS','1'))))
    with ThreadPoolExecutor(max_workers=workers) as pool:
        for index,(log,error) in enumerate(pool.map(compare,enumerate(seeds))):
            for key in log:
                for cmd in log[key]['commands']:
                    report['rungs'][key]['commands'].append(dict(cmd,seed=index))
            if error:raise error
            counts['refused']+=1
    print('transport refused',counts['refused'],'mutations',flush=True)
    report['rungs']['3']['status']='see the combined overlay'
try:
    check()
    report['passed']=True
except BaseException as exc:
    report.update(passed=False,error=str(exc)[-1500:])
    raise
finally:
    if mode=='full':
        data=json.dumps(report,indent=2)
        for val,key in [(str(work),'$WORK'),(str(target),'$CARGO_TARGET_DIR'),(laser,'$LASER'),(str(root),'$CRATE')]:
            data=data.replace(val,key)
        (src/'evidence.json').write_text(data+'\n')
