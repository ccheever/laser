"""Read stock results, replay observed operation transcripts and test K-only state."""
import os,sys,json,hashlib,shutil,re,subprocess,shlex,platform,tempfile
from pathlib import Path

root=Path.cwd()
src=root/'client'
oracle=src/'oracle'
sys.path.insert(0,str(root/'oracle'))
from source import assemble
from sdk import sdk
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'xtc/client'
mode=sys.argv[1] if len(sys.argv)>1 else 'full'
assert mode in ('build','harvest','full','mutate','replay')
if mode=='mutate':
    temp=tempfile.TemporaryDirectory(dir=work/'tmp')
    work=Path(temp.name)
laser=os.environ['LASER']
if sys.platform=='darwin':
    s=os.getenv('XTC_SDK') or sdk()
    if s:os.environ['SDKROOT']=str(s)
    print('client SDK',Path(s).name if s else 'default',flush=True)
source=assemble(root,work,{'client'})
sha=lambda b:hashlib.sha256(b).hexdigest()
report={'modules':{f:sha((work/f).read_bytes()) for f in sorted(set(re.findall(r'from "([^"]+)" import',source)))},'host':platform.platform(),'compiler':os.environ['K_PIN'],'rust':os.environ['EXACT3_PIN'],
        'source_sha256':sha(source.encode()),'rungs':{str(i):{'commands':[]} for i in range(1,4)}}
def run(rung,args,refuse=False):
    args=list(map(str,args))
    result=subprocess.run(args,cwd=work,capture_output=True,text=True)
    entry={'command':shlex.join(args),'exit':result.returncode}
    report['rungs'][str(rung)]['commands'].append(entry)
    log=result.stdout+result.stderr
    if refuse and result.returncode and re.search(r'Error: client assertion [1-9][0-9]*', log):
        entry['expected']=re.search(r'Error: (client assertion [1-9][0-9]*)',log)[1]
    elif result.returncode or refuse:
        raise RuntimeError(entry['command']+'\n'+log[-2100:])
    return log

from emit import check_case


def harvest():
    tree=Path(os.environ['RUST_TREE']).resolve()
    def body(text,name):
        start=text.index('fn '+name+'(')
        return text[start:text.index('\n}',start)+2]+'\n'
    src=tree/'toolchain/src'
    lib=(src/'lib.rs').read_text()
    update=(src/'update.rs').read_text()
    receipt=update[update.index('struct SavedReceipt {'):update.index('\n}',update.index('impl SavedReceipt {'))+2]
    age=update[update.index('    if current && previous != head.core_sha256'):update.index('    let stamp_migrated =')]
    (work/'reference.rs').write_text(body(lib,'refuse')+body(lib,'hex')+receipt+'\n'+body(update,'invalid_receipt')+body(update,'stale')+
        update[update.index('const HEAD_WARNING_SECONDS:'):update.index('\n',update.index('const HEAD_WARNING_SECONDS:'))]+
        'fn ref_age(now:u64,head:ReleaseHead,current:bool,previous:String)->Result<Update>{\n'+age+'Ok(result)\n}\n')
    state=(src/'trust_state.rs').read_text()
    (work/'reference_load.rs').write_text(state[state.index('pub const TRUST_STATE_REL'):state.index('#[derive(Serialize')]+body(state,'load_state'))
    release=(src/'release.rs').read_text()
    at=release.index('pub(crate) fn decode<const')
    (work/'reference_state.rs').write_text('use serde::{Deserialize,Serialize};\n'+
        state[state.index('#[derive(Serialize'):state.index('/// Reads the saved')]+state[state.index('pub(crate) fn decode_state'):]
        +release[at:release.index('\n}',at)+2]+'\n'+body(lib,'io').replace('fn io(','pub(crate) fn io('))
    exchange=(src/'app_exchange.rs').read_text()
    (work/'reference_exchange.rs').write_text('impl Pending {\n'+exchange[exchange.index('    fn finish<'):exchange.index('    /// Putting the displaced file')]+'}\n')
    cache=(src/'cache_update.rs').read_text()
    (work/'reference_cache.rs').write_text('impl CacheUpdate {\n'+cache[cache.index('    pub(crate) fn confirm('):cache.index('fn exists(')])
    for name in ('main.rs','driver.rs','cache_driver.rs','cache.rs','exchange_driver.rs','exchange.rs','state.rs','generated.rs','Cargo.lock'):
        shutil.copyfile(oracle/name,work/name)
    (work/'Cargo.toml').write_text((oracle/'Cargo.toml').read_text().replace('reference/',str(tree)+'/'))
    report['rustc']=run(2,['rustc','--version']).strip()
    run(2,['cargo','rustc','--jobs','1','--offline','--locked','--release','--','-L',work,'-l','static=client'])
    exe=target/'release/xtc-client-oracle'
    if os.name=='posix':
        assert run(2,[exe,'live-load']).strip()=='13 live state pairs'
        report['rungs']['2']['live_load']=13
    results=[json.loads(row) for row in run(2,[exe,'generated']).splitlines()]
    assert [r['kind'] for r in results]==['receipt','age','text','head','cache','encode','decode','exchange','load']
    assert all(r['ok']+r['refused']>=1_000_000 for r in results)
    report['rungs']['2']['generated']=results
    print(sum(r['ok']+r['refused'] for r in results),'generated client comparisons',flush=True)
    return run(2,[exe]).encode()

def trial(rows,only=None):
    tests=['test_xtc_client_private']
    body='\n'+(oracle/'replay.lsrk').read_text()
    for i,row in enumerate(rows):
        if only is not None and i+2!=only:continue
        name=f'test_client_{i}'
        body+=f'\npub fn {name}() -> bool:\n\tfacets no_gc, fuel\n\t{check_case(row)}\n'
        tests.append(name)
    body+='\n@export_abi\npub fn xtc_client_tests() -> u32:\n\tfacets no_gc, fuel\n'
    if only is not None:
        return body+f'\tif not {tests[-1]}(): return {only}\n\treturn 0\n'
    for i,name in enumerate(tests):
        body+=f'\tif not {name}(): return {i+1}\n'
    return body+'\treturn 0\n'

def wasm(code,refuse=False):
    (work/'cases.lsrk').write_text(code)
    (work/'run.js').write_text("""const {exports:m}=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('cases.wasm')))
m.memory.grow(1)
const p=m.__heap_base.value
const st=m.laser_xtc_client_tests(p)
if(st)throw Error('trap '+st)
const failed=new DataView(m.memory.buffer).getUint32(p,true)
if(failed)throw Error('client assertion '+failed)
""")
    run(1,[laser,'build','cases.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=131072','-o','cases.wasm'])
    run(2,['node','run.js'],refuse)

def check():
    global source
    if mode not in ('mutate','replay'):
        run(1,[laser,'verify','xtc.lsrk','--lean'])
        log=run(1,[laser,'build','xtc.lsrk','--release','--lean','--static-lib','libclient.a','--emit-abi','.'])
        a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        report['rungs']['1'].update(approved=a,residual=n-a)
        print('client Lean',a,n-a,'residual',flush=True)
        if mode=='build':return
        data=harvest()
        if mode=='harvest':
            (oracle/'vectors.jsonl').write_bytes(data)
            return
        assert data==(oracle/'vectors.jsonl').read_bytes(),'client transcript changed'
    raw=(oracle/'vectors.jsonl').read_bytes()
    rows=[json.loads(line) for line in raw.splitlines()]
    body=trial(rows)
    if mode=='mutate':
        wasm(source+body)
        return
    counts=report['rungs']['2']
    counts.update(vectors=len(rows),private_tests=1,sha256=sha(raw))
    (work/'cases.lsrk').write_text(source+body)
    log=run(2,[laser,'test','cases.lsrk','--pilot-fuel','50000000'])
    assert f'{len(rows)+1}/{len(rows)+1} passed' in log,log[-500:]
    counts['three_arm']=len(rows)
    print('client three arms',len(rows),'and one private protocol test',flush=True)
    if shutil.which('node') and shutil.which('wasm-ld'):
        wasm(source+body)
        counts['wasm32']=len(rows)
    else:
        counts['wasm_skip']='missing node or wasm-ld'
        if mode=='full':raise RuntimeError('Wasm mutation runner unavailable')
    if mode=='replay':return
    seeds=json.loads((oracle/'seeds.json').read_text())
    counts['refused']=0
    counts['seeds_sha256']=sha((oracle/'seeds.json').read_bytes())
    pinned=(oracle/'witnesses.json').read_bytes()
    witnesses=json.loads(pinned)
    ids={sha(row):n for n,row in enumerate(raw.splitlines(),2)}
    ids['private']=1
    keys=[sha(json.dumps(seed,separators=(',',':')).encode()) for seed in seeds]
    assert len(set(keys))==len(keys) and set(witnesses)<=set(keys)
    assert set(witnesses.values())<=set(ids)
    counts.update(witnesses_sha256=sha(pinned),targeted_assertions=len(witnesses))
    for index,(old,new) in enumerate(seeds):
        assert source.count(old)==1 and old!=new,old
        try:
            witness=witnesses.get(keys[index])
            replay=body if witness is None else trial(rows,only=ids[witness])
            wasm(source.replace(old,new)+replay,True)
            if witness is not None:
                cmd=report['rungs']['2']['commands'][-1]
                cmd['witness']=witness
                assert cmd['expected']==f'client assertion {ids[witness]}',cmd
        except Exception as exc:
            raise RuntimeError(f'seed {index} ({old!r}) failed: {exc}') from exc
        for key in ('1','2'):
            report['rungs'][key]['commands'][-1]['seed']=index
        counts['refused']+=1
    print('client refused',counts['refused'],'mutations',flush=True)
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
