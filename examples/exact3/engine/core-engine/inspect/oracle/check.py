import os, sys, json, shutil, subprocess, re, platform, hashlib
from pathlib import Path as P
import replay

work=P(os.environ['TMPDIR'])
rust=P(os.environ['RUST_TREE'])
package=P('engine/core-engine')
laser=os.environ['LASER']
evidence=dict(exact3=os.environ['EXACT3_PIN'],compiler=os.environ['K_PIN'],host=platform.platform(),rungs={})
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
stage={}
def run(*cmd,cwd=None,fail=False):
    cmd=list(map(str,cmd))
    name=' '.join(cmd).replace(laser,'laser').replace(str(work),'$TMPDIR').replace(str(rust),'$RUST_TREE')
    print(name,flush=True)
    env=os.environ.copy()
    if cmd[:2]==[laser,'test']:
        env['CCC_OVERRIDE_OPTIONS']='#x-fuse-ld=lld'
    result=subprocess.run(cmd,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    stage.setdefault('commands',[]).append([name,result.returncode])
    if fail:
        assert result.returncode and 'FAIL test_ce_' in result.stdout,result.stdout[-1500:]
    elif result.returncode:
        raise RuntimeError(result.stdout[-3000:])
    return result.stdout

def sources():
    files=P("join.list").read_text().splitlines()
    return '\n'.join(P(p).read_text() for p in ['../types.lsrk']+files)+'\n'

def harvest():
    source=(rust/package/'src/development/mod.rs').read_text()
    place=source[source.index('pub struct Place'):source.index('/// A presented mount')]
    if mode=='bench':
        (work/'bench.rs').write_text(place+P('oracle/bench.rs').read_text())
        shutil.copy('oracle/vectors.tsv',work)
        run('rustc','--edition=2021','-O','bench.rs','-L','abi','-lstatic=inspect',cwd=work)
        code='import resource,subprocess,sys;subprocess.run(["./bench"],check=True);print("combined peak RSS",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,"bytes" if sys.platform=="darwin" else "KiB")'
        print(run(sys.executable,'-c',code,cwd=work))
        return
    (work/'places.rs').write_text(place+P('oracle/places.rs').read_text()+'fn main(){places()}')
    run('rustc','--edition=2021','-O','places.rs',cwd=work)
    values=run(work/'places')
    shutil.copy(rust/package/'src/canonical.rs',work)
    shutil.copy('oracle/boundary.rs',work)
    for flags in [[],['--cfg','exact_native']]:
        run('rustc','--edition=2021','-O','boundary.rs',*flags,cwd=work)
        values+=run(work/'boundary')
    path=P('oracle/vectors.tsv')
    if mode=='record': path.write_text(values)
    assert values==path.read_text()
    stage['vectors']=len(values.splitlines())

def main():
    global stage
    stage=evidence['rungs'][1]={}
    evidence['rustc']=run('rustc','--version').strip()
    assert evidence['rustc'].startswith('rustc 1.100.1 ')
    assert 'git='+evidence['compiler'] in run(laser,'--version')
    latest=max(p for p in P('../../../base/snapshot').iterdir() if p.name.isdigit())
    for file in P('vendor/base').rglob('*.lsrk'):
        assert file.read_bytes()==(latest/file.name).read_bytes()
        print(file,'matches',latest)
    src=work/'inspect.lsrk'
    body=sources()
    src.write_text(body)
    stage['sha256']=hashlib.sha256(body.encode()).hexdigest()
    abi=work/'abi'
    abi.mkdir(exist_ok=True)
    for arch in ['native64','wasm32']:
        flags=['--lean','--target='+arch]
        result=json.loads(run(laser,'verify',src,*flags,'--json'))
        assert result['ok'] and result['lean_certify_ok']
        approved=result['lean_approved_sites']
        stage[arch]=dict(approved=approved,residual=result['lean_total_sites']-approved)
        args=['-o',work/'inspect.wasm'] if arch=='wasm32' else ['--emit-abi',abi,'--static-lib',abi/'libinspect.a']
        run(laser,'build',src,*flags,'--release',*args)
    stage=evidence['rungs'][2]={}
    if mode!='k': harvest()
    if mode=='bench': return
    probe=work/'replay.lsrk'
    probe.write_text(body+replay.tests())
    log=run(laser,'test',probe)
    n,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
    assert n==total and n
    stage.update(passed=n,arms=['native -O3','ASan/UBSan forced checks','Pilot'])
    wasm=work/'replay.wasm'
    run(laser,'build',probe,'--lean','--release','--target=wasm32','-o',wasm)
    stage['wasm']=int(run('node','../oracle/wasm_test.js',wasm))
    assert n==stage['wasm']
    stage['refused']=[]
    for old,new in [('tail[mid]=58','tail[mid]=59'),('cols>=2','cols>2'),('seeds&60','seeds&28'),('events=513','events=2')]:
        assert body.count(old)==1
        probe.write_text(body.replace(old,new)+replay.tests())
        run(laser,'test',probe,fail=True)
        stage['refused'].append([old,new])
    print(n,'passed per arm')
    evidence['passed']=True

try:
    main()
except Exception as error:
    stage['error']=str(error)
    raise
finally:
    if mode in ('check','record'):
        P('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
