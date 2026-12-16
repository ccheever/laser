"""Run the two stock rotation suites, then replay each unchanged case through K."""
import hashlib,json,os,platform,re,shlex,subprocess,sys
from pathlib import Path
root=Path.cwd()
sys.path[:0]=[str(root/'oracle/adapter'),str(root/'oracle')]
from audit import audit,instrument
from cases import collect,ROTATION
from prepare import prepare
from sdk import sdk
from replay_rotation import capture,verify

target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
stage=target/'xtc/rotation'
work=stage/'xtc'
tree=work/'rotation-overlay'
original=Path(os.environ['RUST_TREE']).resolve()
env=dict(os.environ)
if sys.platform=='darwin':
    path=env.get('XTC_SDK') or sdk()
    if path:env['SDKROOT']=str(path)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
meta={'compiler':env['K_PIN'],'rust':env['EXACT3_PIN'],'host':platform.platform(),
      'rungs':{'1':{'commands':[]},'2':{'commands':[]}},'passed':False}
def run(level,cmd,cwd,log,settings):
    with (work/log).open('w') as f:
        code=subprocess.run(cmd,cwd=cwd,env=settings,stdout=f,stderr=subprocess.STDOUT).returncode
    text=(work/log).read_text(errors='replace')
    meta['rungs'][str(level)]['commands'].append(dict(command=shlex.join(cmd),exit=code,log=log))
    if code:raise RuntimeError(text[-1200:])
    return text

def check():
    one,two=meta['rungs']['1'],meta['rungs']['2']
    meta['rustc']=run(2,['rustc','--version'],work,'rustc.log',env).strip()
    build=run(1,['./check.sh','build'],root,'build.log',dict(env,CARGO_TARGET_DIR=str(stage)))
    one['approved'],one['residual']=map(int,re.search(r'Lean (\d+) (\d+) residual',build).groups())
    source=(work/'xtc.lsrk').read_text()
    meta.update(source_sha256=sha(work/'xtc.lsrk'),modules={name:sha(work/name)
            for name in sorted(set(re.findall(r'from "([^"]+)" import',source)))})
    base=prepare(original,tree,work)
    capture(base)
    required,fingerprint=instrument(work/'xtc.rs',base/'src')
    for suite,_ in ROTATION:
        path=Path('tests')/(suite+'.rs')
        assert sha(original/'toolchain'/path)==sha(base/path)
    cmd=['cargo','test','--offline','--locked','--jobs','1','--no-fail-fast','-p','exact-toolchain']
    for suite,_ in ROTATION:cmd+=['--test',suite]
    cmd+=['--','--test-threads=1']
    runs=[]
    for name,cwd in [('stock',original),('overlay',tree)]:
        log=work/(name+'.calls')
        log.write_bytes(b'')
        # Keep both trees independent of the storage-only Cargo build.
        settings=dict(env,XTC_SYMBOLS=str(log),XTC_LIB=str(work),
                      CARGO_TARGET_DIR=str(work/('cargo-'+name)))
        text=run(2,cmd,cwd,name+'.log',settings)
        tests=sorted(re.findall(r'^test (\w+) \.\.\. ok$',text,re.M))
        assert len(set(tests))==len(tests)==sum(n for _,n in ROTATION),tests
        if name=='stock':assert not log.stat().st_size,'K calls in the stock control'
        runs.append(tests)
        two[name]=dict(tests=tests,passed=len(tests))
        print(name,len(tests),'passed',flush=True)
    assert runs[0]==runs[1]
    two['overlay'].update(audit(log,required,fingerprint))
    assert two['overlay']['symbols']
    inputs=work/"rotation.jsonl"
    inputs.write_bytes(b"")
    settings["XTC_ROTATION_INPUTS"]=str(inputs)
    cases=collect(work,base,settings,text,required,fingerprint,ROTATION)
    two['separate_cases']=cases
    assert sorted(t for v in cases.values() for t in v['calls'])==runs[0]
    for suite,summary in cases.items():
        assert not summary['unreached_cases']
        print(suite,summary['passed'],sum(sum(t.values()) for t in summary['calls'].values()),'calls',flush=True)
    two['cases_sha256']=hashlib.sha256(json.dumps(cases,sort_keys=True,separators=(',',':')).encode()).hexdigest()
    verify(root,work,original,inputs,cases,env,meta,run,sha)
    meta['passed']=True
try:
    check()
except Exception as exc:
    meta['error']=str(exc)[-1500:]
    raise
finally:
    data=json.dumps(meta,indent=2)
    for value,key in [(str(work),'$WORK'),(str(target),'$CARGO_TARGET_DIR'),(str(root),'$CRATE'),(str(original),'$RUST_TREE')]:
        data=data.replace(value,key)
    (root/'rotation/evidence.json').write_text(data+'\n')
