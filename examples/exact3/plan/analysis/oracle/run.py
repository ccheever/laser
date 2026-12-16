import os, platform, subprocess, sys, json, struct, hashlib, shlex
from pathlib import Path
import shutil, tempfile

src=Path(__file__).resolve().parents[1]
oracle=src/'oracle'
env=os.environ
for key in ('CARGO_TARGET_DIR','LASER_CACHE_DIR','RUST_TREE','LASER_LEAN_CHECK'):
    env[key]=str(Path(env[key]).resolve())
rust_tree=Path(env['RUST_TREE'])
laser=shutil.which(env['LASER'])
if not laser: raise FileNotFoundError(env['LASER'])
laser=str(Path(laser).resolve())
env['PA_RUSTC']=str(Path(shutil.which(env['PA_RUSTC'])).absolute())
output=Path(env.get('PA_OUTPUT_DIR',Path(env['CARGO_TARGET_DIR'])/'plan-analysis')).resolve()
if output==src or src in output.parents: raise ValueError('use an output directory outside the source tree')
output.mkdir(parents=True,exist_ok=True)
scratch=tempfile.TemporaryDirectory(dir=output)
work=Path(scratch.name)
env['PA_WORK']=env['TMPDIR']=str(work)
sys.path.insert(0,str(src))
from join import modules, join, assemble, validate
os.chdir(work)

evidence=dict(host=platform.platform(),rungs={'1':[],'2':[],'3':[]},modules={},ok=False)
def portable(path):
    for folder,label in [(work,'WORK'),(src,'SRC'),(rust_tree,'RUST_TREE'),
                         (os.environ['CARGO_TARGET_DIR'],'CARGO_TARGET_DIR'),(laser,'LASER'),(compiler,'LASER_SOURCE'),(os.environ['PA_RUSTC'],'PA_RUSTC')]:
        path=path.replace(str(folder),'$'+label)
    return path

def run(r,*args,cwd=work,mut=None):
    cmd=list(map(str,args))
    line=portable(shlex.join(cmd))
    print(line[:150],flush=True)
    proc=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    out=proc.stdout
    rec=dict(command=line,cwd=portable(str(cwd)),exit=proc.returncode)
    evidence['rungs'][str(r)].append(rec)
    if cmd[:2]==[laser,'test'] and '--json' in cmd and proc.returncode in (0,1):
        j=json.loads(out)
        assert j['test_report_version']==2 and j['entry_errors']==0 and j['fuel_exhausted']==0,j
        assert [e['path'] for e in j['entries']]==[cmd[2]],j
        entry,=j['entries']
        assert entry['status']=='complete' and entry['tests'],entry
        assert set(j['arms'])=={'native-o3','native-asan-ubsan','pilot'},j
        rec.update(entry=entry,arms=j['arms'])
        if mut:
            expected=sorted('test_pa_'+k for k in mut)
            assert proc.returncode==1 and not j['ok'] and j['failed']==len(expected),j
            assert sorted(t['name'] for t in entry['tests'] if t['status']=='failed')==expected,j
            assert sorted(f['test'] for f in j['failures'])==expected,j
            rec.update(rejected=mut,results=j['failures'])
            return out
        assert all(t['status']=='passed' for t in entry['tests']),entry
        assert j['passed']==len(entry['tests'])
    if proc.returncode or mut:
        rec['failure']=out[-3000:]
        print(out[:3000],out[-1000:])
        raise RuntimeError(line[:160])
    if '--json' in cmd:
        j=json.loads(out)
        assert j['ok']
        if 'arms' in j:
            assert set(j['arms'])=={'native-o3','native-asan-ubsan','pilot'} and j['passed'] and not j['failed']
            rec.update(passed=j['passed'],arms=j['arms'])
        else:
            assert j['verification_mode']=='lean4' and j['lean_certify_ok']
            rec.update(approved=j['lean_approved_sites'],sites=j['lean_total_sites'],residual=len(j['lean_residuals']))
    return out

def artifacts(release):
    options=['--release','--features','exact-plan-analysis/dev-authority'] if release else ['-p','exact-plan-kernel-helpers']
    log=run(2 if release else 3,'cargo','build','--offline','--locked',*options,'-p','exact-plan-analysis','--message-format=json',cwd=rust_tree)
    libs={}
    for line in log.splitlines():
        if line.startswith('{'):
            j=json.loads(line)
            for path in j.get('filenames',[]):
                if path.endswith(('.rlib','.so','.dylib')): libs[j['target']['name']]=path
    return libs

def flags(libs,names):
    dirs=sorted({str(Path(p).parent) for p in libs.values()})
    return ['-Ldependency='+p for p in dirs]+['--extern='+n+'='+libs[n] for n in names.split()]

def rust(name,libs,*extra):
    run(2,os.environ['PA_RUSTC'],'--edition=2021','-Copt-level=3','-Cpanic=abort',oracle/(name+'.rs'),
        *flags(libs,'exact_plan_analysis exact_plan exact_js_value serde_json exact_data_seam'),*extra,'-o',name)
    return run(2,'./'+name)

def build(name,body):
    path=Path(name+'.lsrk')
    path.write_text(body)
    run(1,laser,'verify',path,'--lean','--json')
    run(1,laser,'build',path,'--release','--lean','--static-lib','lib'+name+'.a','--emit-abi',name+'abi')
    run(1,laser,'build',path,'--target=wasm32','--release','--lean','-o',name+'.wasm')

def check(name,parts):
    body=join(parts)
    build(name,body)
    blob=Path(name+'.bin').read_bytes()
    assert (oracle/(name+'.bin')).read_bytes()==blob,name
    panic=oracle/(name+'.panic')
    if panic.exists():
        assert panic.read_bytes()==Path(panic.name).read_bytes(),name
        blob+=panic.read_bytes()
    Path(name+'.vectors').write_bytes(blob)
    i=count=ranges=limits=0
    while i<len(blob):
        op,n,m=struct.unpack_from('<III',blob,i)
        assert op>>30 in (0,1,2)
        ranges+=int(op>>30==2)
        limits+=int(op>>30==1)
        i+=12+n+m
        count+=1
    assert i==len(blob) and count
    state=evidence['modules'][name]=dict(vectors=count,range_panics=ranges,limit_panics=limits,sha256=hashlib.sha256(blob).hexdigest(),mutations=0)
    state['wasm']=int(run(2,'node',oracle/'wasm.js',name))
    assert state['wasm']==count
    data=''.join(f'\\x{x:02x}' for x in blob)
    tests=body+assemble('oracle/replay').replace('pa_ENTRY','pa_'+name)+f'\npub fn test_pa_{name}() -> u32:\n\tfacets no_gc, fuel\n\treturn pa_replay(b"{data}")\n'
    if name=='page': tests+=assemble('oracle/refusal')
    private=oracle/('private_'+name+'.lsrk')
    if private.exists(): tests+=private.read_text()
    path=Path(name+'_test.lsrk')
    path.write_text(validate(tests))
    run(2,laser,'test',path,'--pilot-fuel','200000000','--json')
    from faults import cases
    neg,names=cases(name,body,data,assemble('oracle/replay').replace('pa_ENTRY','pa_'+name),(oracle/'mutations.tsv').read_text())
    path=Path('fault_'+name+'.lsrk')
    path.write_text(validate(neg))
    run(2,laser,'test',path,'--pilot-fuel','200000000','--json',mut=names)
    state['mutations']=len(names)
    print(state,flush=True)

def main():
    published=Path(env.get('PA_BASE',src.parents[1]/'base'))/'snapshot'
    snapshots=sorted(d for d in published.iterdir() if d.is_dir() and d.name.isdigit())
    vendor=src/'vendor/base'
    evidence['base']={}
    for file in sorted(vendor.rglob('*.lsrk')):
        key=file.relative_to(vendor)
        matches=[d.name for d in snapshots if (d/key).is_file() and (d/key).read_bytes()==file.read_bytes()]
        evidence['base'][str(key)]=matches
        print(key,'matches snapshots',matches,flush=True)
        assert matches and matches[-1]==snapshots[-1].name,(key,matches)
    evidence['compiler_pin']=env.get('K_PIN') or env.get('LASER_PIN') or run(1,'git','-C',compiler,'rev-parse','HEAD').strip()
    evidence['compiler_sha256']=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    evidence['rustc']=run(2,env['PA_RUSTC'],'--version',cwd=rust_tree).strip()
    if not evidence['rustc'].startswith('rustc 1.100.1 '):
        raise RuntimeError(evidence['rustc'])
    evidence['exact3_pin']=env.get('EXACT3_PIN') or run(2,'git','rev-parse','HEAD',cwd=rust_tree).strip()
    libs=artifacts(True)
    if 'bench' in sys.argv:
        build('page',join(modules['page']))
        samples=rust('bench',libs,'-L.','-lstatic=page')
        print(samples)
        (output/'bench.csv').write_text(samples)
        return
    import re
    tests=(rust_tree/'plan/analysis/src/device.rs').read_text().split('#[cfg(test)]')[1]
    specs=[s for s in re.findall(r'"(?:[^"\\]|\\.)*"',tests) if 'device.' in s]
    Path('device_cases.rs').write_text('['+','.join(specs)+']')
    tests=(rust_tree/'plan/analysis/src/delivery.rs').read_text().split('#[cfg(test)]')[1]
    strings=re.findall(r'r#"(.*?)"#',tests)
    compat=re.search(r'const COMPAT: &str = (concat!.*?);',tests,re.S)[1]
    Path('delivery_cases.rs').write_text('['+compat+','+','.join('r#"'+s+'"#' for s in strings)+']')
    rust('main',libs)
    debug=artifacts(False)
    run(2,env['PA_RUSTC'],'--edition=2021',oracle/'panics.rs',*flags(debug,'exact_plan exact_plan_analysis'),'-o','panics')
    run(2,'./panics')
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=int(env.get('PA_JOBS','1'))) as pool:
        tasks=[pool.submit(check,name,parts) for name,parts in modules.items() if len(sys.argv)==1 or name in sys.argv]
        for task in tasks: task.result()
    if len(sys.argv)==1 or 'integrated' in sys.argv:
        from integrate import integrate
        parts=(src/'order').read_text()
        build('production',join(parts))
        tests=join(modules['delivery'].replace('linked','authority')+' oracle/production_test')
        Path('production_test.lsrk').write_text(tests)
        run(2,laser,'test','production_test.lsrk','--json')
        fault=tests.replace(assemble('authority'),assemble('linked'))
        assert fault!=tests
        Path('fault_production.lsrk').write_text(fault)
        run(2,laser,'test','fault_production.lsrk','--json',mut=['production'])
        build('integrated',join(parts.replace('authority','linked')))
        for name,state in evidence['modules'].items():
            state['production_wasm']=int(run(2,'node',oracle/'wasm.js',name,'production'))
            assert state['production_wasm']==state['vectors']
            state['integrated_wasm']=int(run(2,'node',oracle/'wasm.js',name,'integrated'))
            assert state['integrated_wasm']==state['vectors']
        integrate(rust_tree,src,work,debug,flags,run,evidence,os.environ['PA_RUSTC'],libs)
    if len(sys.argv)==1:
        from sweeps import verify
        evidence['sweeps']=verify(src,evidence['compiler_pin'])
        evidence['totals']=dict(vectors=sum(m['vectors'] for m in evidence['modules'].values()),
            panics=sum(m['range_panics']+m['limit_panics'] for m in evidence['modules'].values()),
            mutations=sum(len(c['rejected']) if isinstance(c.get('rejected'),list) else int('rejected' in c) for c in evidence['rungs']['2']))
        import csv
        assert set(evidence['integrated_replay'])==set(modules)
        assert set(evidence['panic_replay'])=={p.stem for p in oracle.glob('*.panic')}
        with (src/'coverage.csv').open() as f:
            rows=list(csv.DictReader(f))
        sources={str(p.relative_to(rust_tree)) for p in (rust_tree/'plan/analysis/src').glob('*.rs')}
        assert len(rows)==len(sources) and sources=={r['rust_path'] for r in rows}
        evidence['files']={}
        evidence['rust_lines']=0
        for row in rows:
            name=row['rust_path']
            count=(rust_tree/name).read_bytes().count(b'\n')
            assert count==int(row['rust_lines']) and row['kind']=='src',name
            assert row['status']=='complete' and row['rung']=='3',name
            assert all((src/k).is_file() for k in row['k_paths'].split())
            evidence['files'][name]=dict(rung=int(row['rung']),status=row['status'],lines=count)
            evidence['rust_lines']+=count
    evidence['ok']=True
compiler=Path(env.get('LASER_SOURCE',Path(laser).parent)).resolve()
try: main()
finally:
    if len(sys.argv)==1:
        receipt=work/'evidence.json'
        receipt.write_text(json.dumps(evidence,indent=2)+'\n')
        receipt.replace(output/'evidence.json')
        print('Evidence',output/'evidence.json',flush=True)
    os.chdir(src)
    scratch.cleanup()
