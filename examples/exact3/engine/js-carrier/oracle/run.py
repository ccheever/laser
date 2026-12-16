"""Build from K only, then compare with Exact3 and run the Cargo suites."""
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
from pathlib import Path
from harvest import harvest
from suites import names, checks, source
import mutations

root = Path.cwd()
oracle = root/'oracle'
env = os.environ
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'full'
assert mode in ['full','k','bench','differential']
work = Path(env['CARGO_TARGET_DIR']).resolve()/'js-carrier-check'
if mode=='bench':work = work/'timing'
work.mkdir(parents=True,exist_ok=True)
env['JC_WORK'] = str(work)
env['TMPDIR'] = str(work)
commands = {}

def call(*args):
    args = list(map(str,args))
    label = ' '.join(args).replace(str(work),'$WORK').replace(str(root),'$ROOT').replace(laser,'laser')
    commands[label]=commands.get(label,0)+1
    p = subprocess.run(args,cwd=work,text=True,stdout=subprocess.PIPE)
    if p.returncode:
        print(label,p.stdout[-3000:],flush=True)
        raise SystemExit(p.returncode)
    return p.stdout

def check_vendor():
    exact=root.parents[1]
    paths={'base':'base/snapshot/007','js':'js/api','plan':'plan','wire':'engine/wire'}
    special={'sources':'semantics','values':'shared'}
    versions={}
    for p in sorted((root/'vendor').glob('*/*.lsrk')):
        orig=exact/paths[p.parent.name]/special.get(p.stem,'')/p.name
        if orig.is_file():
            assert p.read_bytes()==orig.read_bytes(),orig
        if p.parent.name=='base' and (exact/'base/snapshot').exists():
            assert sorted((exact/'base/snapshot').glob('*/'+p.name))[-1]==orig
        versions[str(orig.relative_to(exact))]=hashlib.sha256(p.read_bytes()).hexdigest()
    return versions

def save():
    if mode in ['full','differential']:
        output=root/'evidence.json' if mode=='full' else work/'differential.json'
        output.write_text(json.dumps(e,indent=2)+'\n')

def replay(src):
    tests='\n'.join(checks(n) for n in names)
    program=src+'\n'+tests
    count=program.count('fn test_')
    (work/'replay.lsrk').write_text(program)
    report=json.loads(call(laser,'test','replay.lsrk','--target=native64','--json'))
    assert report['ok'] and report['passed']==count
    assert len(report['entries'])==1 and report['entries'][0]['status']=='complete'
    assert report['entries'][0]['path']=='replay.lsrk'
    assert set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    call(laser,'build','replay.lsrk','--target=wasm32','--lean','--release','-o','replay.wasm')
    assert int(call('node',oracle/'wasm.js','replay.wasm',count))==count
    print(count,'Laser tests on each of',report['arms'],'and Wasm',flush=True)
    return dict(passed=count,arms=report['arms'],wasm=count,
                groups={n:checks(n).count('fn test_') for n in names})

def native_and_wasm(src):
    (work/'jc.lsrk').write_text(src)
    lean={}
    for target in ['native64','wasm32']:
        flags=['jc.lsrk','--target='+target,'--lean']
        check=json.loads(call(laser,'verify',*flags,'--json'))
        assert check['ok'] and check['lean_certify_ok']
        count=check['lean_approved_sites']
        lean[target]=dict(approved=count,residual=check['lean_total_sites']-count)
        if target=='native64':
            call(laser,'build',*flags,'--release','--emit-abi','.')
            call('clang','-O3','-ffp-contract=off','-c','jc.c','-o','jc.o')
            (work/'libjc.a').unlink(missing_ok=True)
            call('ar','rcs','libjc.a','jc.o')
        else:
            call(laser,'build',*flags,'--release','-o','jc.wasm')
    return lean

def reference():
    import link
    toolchain=(link.tree/'rust-toolchain.toml').read_text()
    assert e['rustc'].split()[1]==re.search(r'channel\s*=\s*"([^"]+)"',toolchain)[1]
    call('rustc','--edition=2021','-O',oracle/'clock.rs','-o','clock')
    assert call('./clock')==(oracle/'clock.txt').read_text()
    call('rustc','--edition=2021','-Awarnings','-O',oracle/'process.rs','-o','process')
    assert call('./process')==(oracle/'process.txt').read_text()
    assert harvest(work,call)==(oracle/'messages.txt').read_text()
    commands[' '.join(link.cargo)]=1
    out=link.collect()
    commands['rustc --edition=2021 oracle/vectors.rs with Cargo artifacts']=1
    link.compile_all(out,'vectors')
    assert call('./vectors')==(oracle/'vectors.lsrk').read_text()
    return out

def integrate(out):
    import link
    commands['rustc --crate-type=rlib oracle/adapter/lib.rs -lstatic=jc']=1
    commands['rustc --test with Cargo artifacts and adapter']=6
    stock=link.compile_all(out,'adapter')
    assert set(stock)=={'exact_engine_js_carrier','account_ibex','hostless_ibex','local_modules','module_only'}
    runs={}
    for tag,binaries in [('stock',stock),('adapter',{n:work/n for n in stock}),('extra',{'live':work/'live'})]:
        commands[tag+' unfiltered native test binaries']=len(binaries)
        runs[tag]=link.suite(binaries,tag)
        for result in runs[tag].values():
            result['succeeded'].sort()
            result['failures'].sort()
    commands['rustc --test with private probes and run probes:: --nocapture --test-threads=1']=2
    runs['probes']=link.probes(out)
    commands['rustc --test login.rs and run --exact jc_unconsumed_and_held_calls']=2
    runs['login']=login=link.login(out)
    runs['login_match']=login['stock']==login['adapter'] and login['stock']==dict(exit=0,counts=['1 1 1 1 2'])
    runs['dependent']=None
    runs['dependent_mentions_in_lock']=(link.tree/'Cargo.lock').read_text().count('"'+link.pkg+'"')-1
    runs['all_passed']=all(x['exit']==0 for t in ('stock','adapter','extra') for x in runs[t].values())
    runs['same_cases']=runs['adapter']==runs['stock']
    runs['probe_match']=runs['probes'][0]==runs['probes'][1] and runs['probes'][0]['exit']==0
    return runs

src=source(names)
pins=call(laser,'--version').strip()
assert 'git='+env['K_PIN'] in pins
e=dict(compiler=pins, reference=env['EXACT3_PIN'], host=platform.platform(),
       rustc=call('rustc','--version').strip(), commands=commands, rungs={},
       vendor=check_vendor(),program_sha256=hashlib.sha256(src.encode()).hexdigest())
e['rungs'][1]=native_and_wasm(src)
if mode=='bench':
    call('rustc','--edition=2021','-O','--cfg','bench',oracle/'clock.rs','-L',work,'-lstatic=jc','-o','bench')
    proc=subprocess.Popen(['./bench'],cwd=work)
    _,status,rusage=os.wait4(proc.pid,0)
    proc.returncode=os.waitstatus_to_exitcode(status)
    assert proc.returncode==0
    unit=1 if sys.platform=='darwin' else 1024
    print('benchmark peak RSS bytes',rusage.ru_maxrss*unit)
    sys.exit()
print(e['rungs'][1],flush=True)
if mode!='k':
    out=reference()
result=replay(src)
if mode=='k':sys.exit()
result['samples']={name:len((oracle/(name+'.txt')).read_text().splitlines()) for name in ['clock','process','messages']}
result['linked_tests']=(oracle/'vectors.lsrk').read_text().count('fn test_')
result['mutations']=mutations.run(call,work,laser,oracle)
e['rungs'][2]=result
save()
if mode=='full':
    e['rungs'][3]=run=integrate(out)
    save()
    if not run['all_passed'] or not run['probe_match'] or not run['login_match']:
        sys.exit('integration failed, see evidence.json and the logs in $CARGO_TARGET_DIR/js-carrier-check')
