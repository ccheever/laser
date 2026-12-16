"""Read stock results, replay observed operation transcripts and test K-only state."""
import os,sys,json,hashlib,shutil,re,struct,subprocess,shlex,platform,tempfile
from pathlib import Path

root=Path.cwd()
src=root/'transport'
oracle=src/'oracle'
sys.path.insert(0,str(root/'oracle'))
from assembly import assemble
from sdk import sdk
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'xtc/transport'
mode=sys.argv[1] if len(sys.argv)>1 else 'full'
assert mode in ('build','harvest','full','differential','mutate','replay','bench','native','controls','integration')
if mode in ('mutate','bench','native','controls','integration'):
    temp=tempfile.TemporaryDirectory(dir=work/'tmp')
    work=Path(temp.name)
    (work/'tmp').mkdir()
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
    for name in ('main.rs','parents.rs','driver.rs','attempt.rs','settings.rs','roots.rs','bundle.rs','pem.rs','errors.rs','archives.rs','routes.rs','clock.rs','generated.rs','Cargo.lock'):
        shutil.copyfile(oracle/name,work/name)
    (work/'Cargo.toml').write_text((oracle/'Cargo.toml').read_text().replace('reference/',str(tree)+'/'))
    if mode=='controls':
        from transport_impact import instrument
        names=instrument(work/'xtc.rs',src)
    report['rustc']=run(2,['rustc','--version']).strip()
    run(2,['cargo','rustc','--offline','--locked','--release','--','-L',work,'-l','static=transport'])
    exe=target/'release/xtc-transport-oracle'
    if mode=='controls':
        from transport_impact import controls
        raw=(oracle/'vectors.jsonl').read_bytes()
        assert run(2,[exe]).encode()==raw
        outcomes=controls(exe,work,names,raw)
        return outcomes
    if mode=='bench':
        from label_bench import pairs
        print('SemVer labels, 1000000 calls, elapsed ns and peak process bytes',flush=True)
        pairs(exe)
        return
    results=[json.loads(row) for row in run(2,[exe,'generated']).splitlines()]
    assert [r['kind'] for r in results]==['label','origin','timeout','decode32','decode64','commit','headers','head','record','pem','remaining','root_path']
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
    if mode=='integration':
        from integration import joined
        joined(root,target,report,run,sha)
        return
    if mode not in ('mutate','replay'):
        version=run(1,[laser,'--version']).strip()
        assert 'git='+report['compiler'] in version,version
        report['laser']=version
        run(1,[laser,'verify','xtc.lsrk','--lean'])
        log=run(1,[laser,'build','xtc.lsrk','--release','--lean','--static-lib','libtransport.a','--emit-abi','.'])
        a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        report['rungs']['1'].update(approved=a,residual=n-a)
        print('transport Lean',a,n-a,'residual',flush=True)
        if mode=='build':return
        if mode=='bench':return harvest()
        if mode=='controls':
            report['rungs']['2']['impact']=harvest()
            return
        # The shared probes write receipts next to their sources.
        # Run unchanged copies without publishing into another group.
        with tempfile.TemporaryDirectory(dir=work/'tmp') as temp:
            mirror=Path(temp)
            shutil.copyfile(root/'types.lsrk',mirror/'types.lsrk')
            (mirror/'oracle').symlink_to(root/'oracle',target_is_directory=True)
            (mirror/'shared').mkdir()
            shutil.copy2(root/'shared/check.sh',mirror/'shared/check.sh')
            for suite in ('commit','deadline','origin','archive','download','transfer'):
                folder=mirror/'shared'/suite
                shutil.copytree(root/'shared'/suite,folder)
                run(2,['./shared/'+suite+'/check.sh'],directory=mirror)
                report[suite+'_sha256']=sha((folder/'evidence.json').read_bytes())
        data=harvest()
        if mode=='harvest':
            (oracle/'vectors.jsonl').write_bytes(data)
            return
        assert data==(oracle/'vectors.jsonl').read_bytes(),'transport transcript changed'
        if mode=='native':
            print(len(data.splitlines()),'native comparisons',flush=True)
            return
    if mode in ('full','differential'):
        run(2,[sys.executable,'-B',oracle/'check.py','controls'],directory=root)
        proof=(oracle/'impact.json').read_bytes()
        control=json.loads(proof)
        assert control['passed']
        assert all(control[k]==report[k] for k in ('host','compiler','rust','modules','source_sha256','laser','rustc'))
        count=len(control['rungs']['2']['impact'])
        report['rungs']['2'].update(impact_sha256=sha(proof),controls=count)
        print('transport omitted and changed answers detected',count,flush=True)
    raw=(oracle/'vectors.jsonl').read_bytes()
    rows=[json.loads(line) for line in raw.splitlines()]
    body=trial(rows)
    if mode=='mutate':
        wasm(source+body)
        return
    counts=report['rungs']['2']
    counts.update(vectors=len(rows),private_tests=1,sha256=sha(raw))
    (work/'cases.lsrk').write_text(source+body)
    log=run(2,[laser,'test','cases.lsrk','--json','--native-timeout-ms','3600000'])
    result=json.JSONDecoder().raw_decode(log.lstrip())[0]
    assert result['ok'] and result['passed']==len(rows)+1,log[-500:]
    assert [(e['path'],e['status']) for e in result['entries']]==[('cases.lsrk','complete')]
    counts['three_arm']=len(rows)
    print('transport three arms',len(rows),'and one private protocol test',flush=True)
    if shutil.which('node') and shutil.which('wasm-ld'):
        wasm(source+body)
        counts['wasm32']=len(rows)
    else:
        counts['wasm_skip']='missing node or wasm-ld'
        if mode in ('full','differential'):raise RuntimeError('Wasm mutation runner unavailable')
    if mode=='replay':return
    from mutations import compare_seeds
    from integration import joined
    def mutations():
        compare_seeds(oracle, work, source, raw, body,
                      lambda n: trial(rows, only=n), wasm, report['rungs'])
        counts['passed']=True
        print('transport refused',counts['refused'],'mutations',flush=True)
    # The audit has a separate work tree and only writes rung 3.
    # With two Cargo jobs plus two mutation workers the lane uses four.
    if mode=='differential':
        mutations()
        return
    if os.getenv('XTC_PARALLEL_JOIN')=='1':
        from concurrent.futures import ThreadPoolExecutor
        assert int(os.environ['CARGO_BUILD_JOBS'])<=2
        with ThreadPoolExecutor(max_workers=1) as pool:
            audit=pool.submit(joined,root,target,report,run,sha)
            mutations()
            audit.result()
    else:
        mutations()
        joined(root,target,report,run,sha)

try:
    check()
    report['passed']=True
except BaseException as exc:
    report.update(passed=False,error=str(exc)[-1500:])
    raise
finally:
    if mode in ('full','controls','integration','differential'):
        data=json.dumps(report,indent=2)
        for val,key in [(str(work),'$WORK'),(str(target),'$CARGO_TARGET_DIR'),(laser,'$LASER'),(str(root),'$CRATE')]:
            data=data.replace(val,key)
        destination={'full':src/'evidence.json','controls':oracle/'impact.json',
                     'differential':work/'differential.json',
                     'integration':target/'xtc/transport/join.json'}[mode]
        destination.write_text(data+'\n')
