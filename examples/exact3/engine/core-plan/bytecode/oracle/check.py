from pathlib import Path
import hashlib, json, os, platform, re, shlex, subprocess, sys, tempfile
from join import join, native
from integration import integrated
from followup import followup
from challenges import repeat
from probe import probe
from concurrent.futures import ThreadPoolExecutor

root=Path.cwd()
if 'CARGO_TARGET_DIR' not in os.environ:
    os.environ['CARGO_TARGET_DIR']=tempfile.mkdtemp(prefix='cp_bytecode_')
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
os.environ.setdefault('LASER_CACHE_DIR',str(target/'laser-cache'))
target.mkdir(parents=True,exist_ok=True)
work=Path(tempfile.mkdtemp(prefix='bytecode_',dir=target))
os.environ['TMPDIR']=str(work)
os.environ['CARGO_PROFILE_RELEASE_LTO']='false'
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
    if m:=re.search(r'(?<![0-9])(\d{1,10})/(\d{1,10}) CheckIr sites approved by Lean',result):
        info.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if m:=re.search(r'LEAN (\d{1,10})/(\d{1,10})',result):
        info.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if m:=re.search(r'(?<![0-9])(\d{1,10})/(\d{1,10}) passed',result):
        info.update(passed=int(m[1]),total=int(m[2]))
    if not refuse and not p.returncode and cmd[0:2] == (laser, 'test'):
        if not info.get('total') or info['total'] != info.get('passed'):
            raise RuntimeError(f'No successful three-arm test report: {command}')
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
        run(0,'rustc','--edition=2021','--cfg','test','--cfg','bench','-Cpanic=abort','-O','-Adead_code',*args,root/'oracle/main.rs','-Lnative=abi','-lstatic=cpbc','-o','bench')
        proc=subprocess.Popen(['./bench'],cwd=work)
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        if proc.returncode: raise RuntimeError('bench failed')
        print('combined peak RSS bytes',usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
        return
    run(2,'rustc','--edition=2021','--cfg','test','-Adead_code',*args,root/'oracle/main.rs','-o','pinned')
    return run(2,'./pinned'), args

from suite import suite

def snapshots():
    base=Path(os.environ.get('CP_BASE_DIR',root.parents[2]/'base'))/'snapshot'
    published=sorted(d for d in base.iterdir() if d.is_dir() and d.name.isdigit())
    for copy in sorted(Path('vendor/base').rglob('*.lsrk')):
        matches=[d.name for d in published if (d/copy.name).is_file()
                 and (d/copy.name).read_bytes()==copy.read_bytes()]
        print(copy, 'matches', matches, flush=True)
        if not matches or matches[-1]!=published[-1].name:
            raise RuntimeError(f'{copy} needs base snapshot {published[-1].name}')
        ev.setdefault('base',{})[str(copy)]=matches
    if not ev.get('base'): raise RuntimeError('missing vendored base files')

def generated(args):
    run(2,'rustc','--edition=2021','--cfg','test','--cfg','generated','-O','-Adead_code',
        *args,root/'oracle/generated.rs','-Lnative=abi','-lstatic=cpbc','-o','generated')
    output=run(2,'./generated')
    print(output,flush=True)
    ev['rungs'][2][-1]['results']=output.splitlines()
    counts=dict(re.findall(r'(\w+)=(\d+)',output))
    for label in ['scan','literal','flow','guard','clipboard','raw_utf8','commands','replies','root_font','dialogs','haptic','seek','wakes','resource_sets']:
        if int(counts.get(label,0)) < 1_000_000: raise RuntimeError('missing generation: '+label)
    probe(work,run,args,ev['rungs'][2])

def main():
    if sys.argv[1:] not in ([],['rung2'],['sweep'],['mutant'],['recheck'],['bench'],['followup']):
        raise SystemExit('usage: ./check.sh [rung2|bench|sweep|mutant|followup|recheck]')
    if sys.argv[1:] not in (['sweep'],['mutant']): snapshots()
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
    vectors,args=harness()
    if vectors!=Path('oracle/vectors.tsv').read_text(): raise ValueError('Rust oracle changed')
    tests,n=suite()
    (work/'bytecode.lsrk').write_text(native(work))
    (work/'replay.lsrk').write_text(source+tests)
    run(1,laser,'build','bytecode.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcpbc.a')
    (work/'standalone.lsrk').write_text(source)
    run(1,laser,'verify','standalone.lsrk','--lean')
    ev['vectors_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    generated(args)
    errors=[]
    # Two Cargo jobs plus the three-arm suite and one wasm mutation.
    repeats=[]
    with ThreadPoolExecutor(max_workers=2) as executor:
        integration=None
        if not sys.argv[1:]:
            integration=executor.submit(integrated,root,rust,work,target,config,ev['rungs'][3])
        audit=executor.submit(repeat,work,laser,source,tests+Path('oracle/boundary.lsrk').read_text(),repeats,integration)
        run(2,laser,'test','replay.lsrk',vectors=n)
        total=ev['rungs'][2][-1]['total']
        run(1,laser,'build','replay.lsrk','--target=wasm32','--release','--lean','-o','bytecode.wasm')
        run(2,'node',root/'oracle/wasm.js','bytecode.wasm',str(total),vectors=n)
        for line in Path('oracle/seeds.tsv').read_text().splitlines():
            old,new=line.split('\t')
            new=new.replace(r'\n','\n').replace(r'\t','\t')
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
        ev['rung2_exit']=int(bool(errors))
        print('Rung 2 exit',ev['rung2_exit'],flush=True)
        if integration is not None:
            try: integration.result()
            except RuntimeError as e: errors.append(('integration',str(e)))
    if errors: raise RuntimeError(errors)

ev=dict(rungs={i:[] for i in [1,2,3]})
if __name__=='__main__':
    try: main()
    finally:
        if sys.argv[1:]==['rung2']: Path('rung2.json').write_text(json.dumps(ev,indent=2)+'\n')
        if not sys.argv[1:]: Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
        if sys.argv[1:]==['recheck']: Path('recheck.json').write_text(json.dumps(ev,indent=2)+'\n')
        if sys.argv[1:]==['followup']: Path('mutation-followup.json').write_text(json.dumps(ev,indent=2)+'\n')
