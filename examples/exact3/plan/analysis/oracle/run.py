import os, platform, subprocess, sys, json, struct, hashlib, shlex
from pathlib import Path
src=Path.cwd()
oracle=src/'oracle'
root=Path(os.environ['LANE_ROOT'])
work=root/'scratch/analysis'
work.mkdir(exist_ok=True)
os.chdir(work)
laser=os.environ['LASER']
pins=Path(os.environ['KPORT'])
evidence=dict(host=platform.platform(),compiler_pin=(pins/'compiler-pin').read_text().strip(),
              exact3_pin=(pins/'exact3-pin').read_text().strip(),rungs={'1':[],'2':[],'3':[]},modules={},ok=False)
def run(r,*args,cwd=work,mut=None):
    cmd=list(map(str,args))
    line=shlex.join(cmd).replace(str(root),'$LANE_ROOT')
    print(line[:150],flush=True)
    proc=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    out=proc.stdout
    rec=dict(command=line,cwd=str(cwd.relative_to(root)),exit=proc.returncode)
    evidence['rungs'][str(r)].append(rec)
    if mut and proc.returncode and 'FAIL test_pa_'+mut in out:
        rec['rejected']=mut
        return out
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
    log=run(2 if release else 3,'cargo','build','--offline','--locked',*options,'-p','exact-plan-analysis','--message-format=json',cwd=root/'rust')
    libs={}
    for line in log.splitlines():
        if line.startswith('{'):
            j=json.loads(line)
            for path in j.get('filenames',[]):
                if path.endswith(('.rlib','.so')): libs[j['target']['name']]=path
    return libs

def flags(libs,names):
    dirs=sorted({str(Path(p).parent) for p in libs.values()})
    return ['-Ldependency='+p for p in dirs]+['--extern='+n+'='+libs[n] for n in names.split()]

def rust(name,libs,*extra):
    run(2,os.environ['PA_RUSTC'],'--edition=2021','-Copt-level=3','-Cpanic=abort','-Clto=fat',oracle/(name+'.rs'),
        *flags(libs,'exact_plan_analysis exact_plan exact_js_value serde_json exact_data_seam'),*extra,'-o',name)
    return run(2,'./'+name)

modules={'page':'vendor/plan/types vendor/plan/page common page'}
modules['reads']='vendor/plan/types vendor/base/number types common format plan viewport viewport_reads'
modules['project']='vendor/plan/types vendor/base/text vendor/base/number vendor/num/records vendor/num/decimal vendor/num/writer vendor/num/digits vendor/num/text common format viewport media'
modules['surface']='vendor/plan/types vendor/plan/reader vendor/base/number vendor/num/records vendor/num/decimal types common format plan lib canvas_performance surface_record strings reader decode'
modules['check']='vendor/plan/types vendor/base/text vendor/base/number vendor/base/json common format tools'
modules['values']='vendor/plan/types vendor/plan/reader vendor/base/number common format plan lib canvas_performance surface_record values'
modules['scans']='vendor/plan/types common plan rows row_deps scans'
modules['delivery']='vendor/plan/types types common space strings oracle/linked delivery'
modules['device']='vendor/plan/types types common space device_table device' 
modules['viewport']='vendor/plan/types vendor/base/number common format viewport'
def join(parts):
    if 'delivery' in parts.split(): parts='vendor/base/text vendor/base/number vendor/base/json '+parts
    return '\n'.join(l for l in join_raw(parts).splitlines() if not l.startswith('from '))+'\n'

def join_raw(parts):
    return '\n'.join((src/(p+'.lsrk')).read_text() for p in parts.split())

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
    i=count=0
    while i<len(blob):
        op,n,m=struct.unpack_from('<III',blob,i)
        i+=12+n+m
        count+=1
    assert i==len(blob) and count
    state=evidence['modules'][name]=dict(vectors=count,sha256=hashlib.sha256(blob).hexdigest(),mutations=0)
    state['wasm']=int(run(2,'node',oracle/'wasm.js',name))
    assert state['wasm']==count
    data=''.join(f'\\x{x:02x}' for x in blob)
    tests=body+join('oracle/replay').replace('pa_ENTRY','pa_'+name)+f'\npub fn test_pa_{name}() -> u32:\n\tfacets no_gc, fuel\n\treturn pa_replay(b"{data}")\n'
    path=Path(name+'_test.lsrk')
    path.write_text(tests)
    run(2,laser,'test',path,'--json')
    for line in (oracle/'mutations.tsv').read_text().splitlines():
        group,old,new=line.split('\t')
        if group!=name: continue
        assert body.count(old)==1,old
        path=Path('fault_'+name+str(state['mutations'])+'.lsrk')
        path.write_text(tests.replace(old,new,1))
        run(2,laser,'test',path,mut=name)
        state['mutations']+=1
    assert state['mutations']
    print(state,flush=True)
    (oracle/(name+'.bin')).write_bytes(blob)

def main():
    libs=artifacts(True)
    if 'bench' in sys.argv:
        build('page',join(modules['page']))
        samples=rust('bench',libs,'-L.','-lstatic=page')
        print(samples)
        (oracle/'bench.csv').write_text(samples)
        return
    import re
    tests=(root/'rust/plan/analysis/src/device.rs').read_text().split('#[cfg(test)]')[1]
    specs=[s for s in re.findall(r'"(?:[^"\\]|\\.)*"',tests) if 'device.' in s]
    Path('device_cases.rs').write_text('['+','.join(specs)+']')
    tests=(root/'rust/plan/analysis/src/delivery.rs').read_text().split('#[cfg(test)]')[1]
    strings=re.findall(r'r#"(.*?)"#',tests)
    compat=re.search(r'const COMPAT: &str = (concat!.*?);',tests,re.S)[1]
    Path('delivery_cases.rs').write_text('['+compat+','+','.join('r#"'+s+'"#' for s in strings)+']')
    rust('main',libs)
    for name,parts in modules.items():
        if len(sys.argv)==1 or name in sys.argv: check(name,parts)
    if len(sys.argv)==1 or 'integrated' in sys.argv:
        from integrate import integrate
        parts='vendor/plan/types vendor/plan/reader vendor/plan/page vendor/base/text vendor/base/number vendor/base/json vendor/num/records vendor/num/decimal vendor/num/writer vendor/num/digits vendor/num/text types common format space strings page device_table device oracle/linked delivery plan lib canvas_performance surface_record values reader decode rows row_deps scans tools viewport viewport_reads media'
        body=join_raw(parts)
        body='\n'.join(l for l in body.splitlines() if not l.startswith('from '))+'\n'
        build('integrated',body)
        integrate(root,src,work,artifacts(False),flags,run,evidence,os.environ['PA_RUSTC'])
    evidence['ok']=True
try: main()
finally:
    if len(sys.argv)==1:
        (src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
