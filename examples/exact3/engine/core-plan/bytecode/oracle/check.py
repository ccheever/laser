from pathlib import Path
import hashlib, json, os, platform, re, shlex, subprocess, sys, tempfile
from join import join, native
from integration import integrated
from followup import followup
from challenges import repeat
from concurrent.futures import ThreadPoolExecutor

root=Path.cwd()
if 'CARGO_TARGET_DIR' not in os.environ:
    os.environ['CARGO_TARGET_DIR']=tempfile.mkdtemp(prefix='cp_bytecode_')
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
os.environ.setdefault('LASER_CACHE_DIR',str(target/'laser-cache'))
target.mkdir(parents=True,exist_ok=True)
work=Path(tempfile.mkdtemp(prefix='bytecode_',dir=target))
os.environ['TMPDIR']=str(work)
laser=os.environ['LASER']
rust=Path(os.environ.get('RUST_TREE') or os.environ.get('EXACT3_BASE') or '.').resolve()
os.environ.update(RUST_TREE=str(rust),OUT_DIR=str(work))
def pin():
    for key in ('K_PIN','LASER_PIN'):
        if os.environ.get(key): return os.environ[key]
    f=Path(os.environ.get('KPORT','.'))/'compiler-pin'
    if f.exists(): return f.read_text().strip()
    return subprocess.check_output(['git','-C',Path(laser).resolve().parent,'rev-parse','HEAD'],text=True).strip()

def clean(s):
    for key,v in [('BUILD',work),('PORT',root),('RUST_TREE',rust),('CARGO_TARGET_DIR',target),('LASER',laser)]:
        s=s.replace(str(v),'$'+key)
    return s.replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')

def run(rung,*cmd,cwd=work,refuse=False,**info):
    command=clean(shlex.join(map(str,cmd)))
    print(command[:125],flush=True)
    p=subprocess.run(cmd,cwd=cwd,text=True,capture_output=True)
    result=p.stdout+p.stderr
    if rung:
        ev['rungs'][rung].append(info)
        info.update(command=command,exit=p.returncode,cwd=clean(str(cwd)))
    if m:=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',result):
        info.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if m:=re.search(r'LEAN (\d+)/(\d+)',result):
        info.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if m:=re.search(r'(\d+)/(\d+) passed',result):
        info.update(passed=int(m[1]),total=int(m[2]))
    if refuse:
        info.update(refused=bool(p.returncode and info.get('passed',0)<info.get('total',0)))
    if (refuse and not info['refused']) or (not refuse and p.returncode):
        info.update(error=clean(result[-2600:]))
        raise RuntimeError(info['error'])
    return p.stdout

config=['--offline','--locked','--config','profile.dev.package."*".opt-level=0']
def harness(log=None):
    if log is None:
        if sys.argv[1:]==['bench']:
            log=run(2,'cargo','build','--offline','--locked','--release','-p','exact-core-plan','--message-format=json',cwd=rust)
        else:
            log=run(2,'cargo','test',*config,'-p','exact-core-plan','-p','exact-core-cost','--no-run','--message-format=json',cwd=rust)
    libs={}
    paths=set()
    for line in log.splitlines():
        obj=json.loads(line)
        if 'out_dir' in obj and (Path(obj['out_dir'])/'admission.rs').exists():
            out=Path(obj['out_dir'])
        for f in obj.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):
                paths.add(str(Path(f).parent))
                libs[obj['target']['name']]=f
    # Compile private readers verbatim with the pin's generated guard table.
    table=(out/'admission.rs').read_text()
    (work/'guards.rs').write_text(re.search(r'pub\(crate\) const GUARD_CALLS:.*?\n\];',table,re.S)[0])
    theme=(rust/'engine/core-plan/src/theme.rs').read_text()
    (work/'token.rs').write_text('use exact_plan::Plan;\n'+re.search(r'pub fn any_token.*?\n}',theme,re.S)[0])
    imports=['exact_plan','exact_core_plan','exact_core_eval','exact_core']
    if sys.argv[1:]!=['bench']: imports.append('contract')
    args=[f'--extern={name}={libs[name]}' for name in imports]+['-Ldependency='+p for p in sorted(paths)]
    if sys.argv[1:]==['bench']:
        run(0,'rustc','--edition=2021','--cfg','test','--cfg','bench','-Cpanic=abort','-Clto=thin','-O','-Adead_code',*args,root/'oracle/main.rs','-Lnative=abi','-lstatic=cpbc','-o','bench')
        proc=subprocess.Popen(['./bench'],cwd=work)
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        if proc.returncode: raise RuntimeError('bench failed')
        print('combined peak RSS bytes',usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
        return
    run(2,'rustc','--edition=2021','--cfg','test','-Adead_code',*args,root/'oracle/main.rs','-o','pinned')
    return run(2,'./pinned')

from suite import suite

def main():
    source=join()
    if sys.argv[1:]==['sweep']:
        expanded=suite()[0]+Path('oracle/boundary.lsrk').read_text()
        (work/'trial.lsrk').write_text(source+expanded)
        run(0,laser,'build','trial.lsrk','--dev','--target=wasm32','--lean','-o','trial.wasm')
        run(0,'node',root/'oracle/wasm.js','trial.wasm',str(expanded.count('pub fn test_cp_bytecode_')))
        return
    if sys.argv[1:]==['mutant']:
        (work/'replay.lsrk').write_text(source+suite()[0]+Path('oracle/boundary.lsrk').read_text())
        run(0,laser,'test','replay.lsrk')
        return
    ev.update(exact3=os.environ['EXACT3_PIN'],compiler=pin(),rustc=run(0,'rustc','--version').strip(),
              host=platform.platform(),sha256={k:hashlib.sha256(Path(os.environ[k]).read_bytes()).hexdigest() for k in ('LASER','LASER_LEAN_CHECK')})
    if sys.argv[1:]==['recheck']:
        repeat(work,laser,source,suite()[0]+Path('oracle/boundary.lsrk').read_text(),ev['rungs'][2])
        return
    if sys.argv[1:]==['followup']:
        followup(work,run,laser,source,suite()[0])
        return
    if sys.argv[1:]==['bench']:
        (work/'bytecode.lsrk').write_text(native(work))
        run(0,laser,'build','bytecode.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcpbc.a')
        harness()
        return
    vectors=harness()
    if vectors!=Path('oracle/vectors.tsv').read_text(): raise ValueError('Rust oracle changed')
    tests,n=suite()
    (work/'bytecode.lsrk').write_text(native(work))
    (work/'replay.lsrk').write_text(source+tests)
    run(1,laser,'build','bytecode.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcpbc.a')
    (work/'standalone.lsrk').write_text(source)
    run(1,laser,'verify','standalone.lsrk','--lean')
    ev['vectors_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    errors=[]
    # Two Cargo jobs plus the three-arm suite and one wasm mutation.
    repeats=[]
    with ThreadPoolExecutor(max_workers=2) as executor:
        integration=executor.submit(integrated,root,rust,work,target,config,ev['rungs'][3])
        audit=executor.submit(repeat,work,laser,source,tests+Path('oracle/boundary.lsrk').read_text(),repeats,integration)
        run(2,laser,'test','replay.lsrk',vectors=n)
        total=ev['rungs'][2][-1]['total']
        run(1,laser,'build','replay.lsrk','--target=wasm32','--release','--lean','-o','bytecode.wasm')
        run(2,'node',root/'oracle/wasm.js','bytecode.wasm',str(total),vectors=n)
        for line in Path('oracle/seeds.tsv').read_text().splitlines():
            old,new=line.split('\t')
            assert source.count(old)==1,old
            (work/'fault.lsrk').write_text(source.replace(old,new)+tests)
            try:
                run(2,laser,'test','fault.lsrk',refuse=True,seed=old,replacement=new)
            except RuntimeError as e:
                errors.append((old,str(e)))
            print('mutation',old,ev['rungs'][2][-1]['refused'],flush=True)
        followup(work,run,laser,source,tests)
        try: audit.result()
        except RuntimeError as e: errors.append(('recheck',str(e)))
        finally: ev['rungs'][2].extend(repeats)
        try: integration.result()
        except RuntimeError as e: errors.append(('integration',str(e)))
    if errors: raise RuntimeError(errors)

ev=dict(rungs={i:[] for i in [1,2,3]})
if __name__=='__main__':
    try: main()
    finally:
        if not sys.argv[1:]: Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
        if sys.argv[1:]==['recheck']: Path('recheck.json').write_text(json.dumps(ev,indent=2)+'\n')
        if sys.argv[1:]==['followup']: Path('mutation-followup.json').write_text(json.dumps(ev,indent=2)+'\n')
