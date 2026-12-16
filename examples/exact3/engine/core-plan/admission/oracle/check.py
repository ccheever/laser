import csv, hashlib, json, os, re, shlex, shutil, subprocess, sys
from pathlib import Path
from replay import source, tests, verify

root=Path.cwd()
sys.path.append(str(root.parent/'oracle'))
from pins import pins
laser=Path(os.environ['LASER']).resolve()
rust=Path(os.environ['RUST_TREE']).resolve()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'admission'
work.mkdir(exist_ok=True,parents=True)
os.environ.update(TMPDIR=str(work),CARGO_PROFILE_RELEASE_LTO='false')
evidence=dict(**pins(rust,laser),rungs={'1':[],'2':[],'3':[]})
version=subprocess.check_output([laser,'--version'],text=True)
assert 'git='+evidence['compiler'] in version
evidence['version']=version.strip()
evidence['source_sha256']=hashlib.sha256(source().encode()).hexdigest()

def clean(s):
    for p,n in [(laser,'LASER'),(work,'WORK'),(rust,'RUST_TREE'),(root,'PORT'),(work.parent,'CARGO_TARGET_DIR')]:
        s=s.replace(str(p),'$'+n)
    return s

def run(r,*args,cwd=work,label=None,**options):
    print(label or clean(shlex.join(list(map(str,args)))), flush=True)
    proc=subprocess.run(args,cwd=cwd,capture_output=True,text=True,**options)
    row=dict(command=label or clean(shlex.join(list(map(str,args)))),exit=proc.returncode)
    evidence['rungs'][str(r)].append(row)
    if proc.returncode:
        row['error']=clean((proc.stdout+proc.stderr)[-1500:])
        raise RuntimeError(row)
    m=re.search(r'(\d+)/(\d+) (?:CheckIr sites approved|sites Lean-certified)',proc.stdout+proc.stderr)
    if m:
        row['approved']=int(m[1])
        row['residual']=int(m[2])-int(m[1])
    if r==1 and not m:
        m=re.search(r"LEAN ([0-9]+)\/([0-9]+)",proc.stdout+proc.stderr)
        assert m,proc.stdout+proc.stderr
        row.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    return proc,row

def cargo():
    p,_=run(2,'cargo','build','--release','--offline','--locked','--message-format=json','-p','exact-core-plan','-p','exact-plan',cwd=rust)
    return libraries(p.stdout)

def libraries(log):
    libs={}
    for line in log.splitlines():
        entry=json.loads(line)
        if entry['reason']=='compiler-artifact':
            for f in entry['filenames']:
                if f.endswith(('.rlib','.so','.dylib','.rmeta')):
                    libs[f]=Path(f)
                    if f.endswith('.rlib'): libs[entry['target']['name']]=Path(f)
    return libs

def compile_rs(name,libs,names):
    args=[]
    for parent in sorted(set(lib.parent for lib in libs.values())):
        args+=['-L','dependency='+str(parent)]
    for n in names: args+=['--extern',n+'='+str(libs[n])]
    shutil.copy(root/'oracle'/name,work)
    if name=='selection.rs': args+=['--cfg','exact_tier2_text']
    run(2,'rustc','--edition=2021','-O','-Cpanic=abort',name,'-L','abi','-lstatic=cpadm',*args,
        label='rustc -O -Cpanic=abort --edition=2021 '+name+' -L abi -lstatic=cpadm $CARGO_LIBS')

def library():
    (work/'admission.lsrk').write_text(source())
    run(1,laser,'verify','admission.lsrk','--lean')
    (work/'abi').mkdir(exist_ok=True)
    run(1,laser,'build','admission.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcpadm.a')

def vectors():
    text=(rust/'engine/core-plan/tests/regions.rs').read_text()
    inputs=re.findall(r'\.extend\((\[Opcode::LoadDerive as u8,[^\]]+Opcode::Return as u8\])\)',text)
    assert inputs
    (work/'fixtures.rs').write_text('{\n'+''.join('emit(&'+s+',Opcode::LoadDerive);\n' for s in inputs)+'}')
    libs=cargo()
    compile_rs('direct.rs',libs,['exact_plan','exact_core_plan'])
    p,row=run(2,'./direct','vectors')
    ns,checksum,accepted,total=map(int,p.stderr.split())
    row.update(accepted=accepted,generated=total,fixtures=len(inputs),vectors=len(p.stdout.splitlines()))
    assert total>=1000000 and 0<accepted<total
    compare('direct.vec',p.stdout)
    if 'bench' in sys.argv: return
    shutil.copy(rust/'engine/core-plan/src/state/selection.rs',work/'selection_impl.rs')
    compile_rs('selection.rs',libs,['exact_plan','exact_core_plan'])
    p,row=run(2,'./selection')
    compare('selection.vec',p.stdout)
    lines=p.stdout.splitlines()
    row.update(driver_traces=sum(len(s.split()) for s in lines[:256]),keys=len(lines)-256)


    compile_rs('predicates.rs',libs,['exact_core_plan','exact_plan','exact_core_eval'])
    p,row=run(2,'./predicates')
    row['generated_per_key_reader']=int(p.stderr.strip())
    assert row['generated_per_key_reader']>=1000000
    for tag,name in [('L','links'),('S','support')]:
        values=[s[2:] for s in p.stdout.splitlines(True) if s.startswith(tag+' ')]
        assert values
        row[name]=len(values)
        compare(name+'.vec',''.join(values))

def compare(path,actual):
    path=Path('oracle',path)
    if 'harvest' in sys.argv and not path.exists(): path.write_text(actual)
    assert path.read_text()==actual,path

def portable():
    (work/'suite.lsrk').write_text(source()+tests())
    p,row=run(2,laser,'test','suite.lsrk','--json','--native-timeout-ms','3600000')
    data=json.loads(p.stdout)
    verify(data)
    row.update(passed=data['passed'],entries=data['entries'][0]['status'])
    run(1,laser,'build','suite.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152','-o','suite.wasm')
    p,row=run(2,'node',root/'oracle/wasm.js')
    row['passed']=int(p.stdout)
    assert row['passed']==data['passed']

def mutations():
    for f in Path('join.txt').read_text().splitlines():
        path=work/(f+'.tsv')
        path.unlink(missing_ok=True)
        os.environ['FAULT']=Path(f).stem
        p,row=run(2,'kmutate',f,'--root','.','--run','python3 -B oracle/mutant.py','--out',path,cwd=root)
        with path.open() as file: rows=list(csv.DictReader(file,delimiter='\t'))
        row.update(tried=len(rows),refused=sum(x['result']=='refused' for x in rows))
        print(row)
        assert rows and row['refused']==len(rows),path

def benchmark():
    pairs=[]
    for i in range(7):
        pair={}
        for arm in (['rust','k'] if i%2==0 else ['k','rust']):
            code='import resource,subprocess; print(subprocess.check_output(["./direct","'+arm+'"],stderr=subprocess.STDOUT,text=True).strip(),resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
            ns,digest,hits,n,rss=map(int,subprocess.check_output([sys.executable,'-c',code],cwd=work).split())
            pair[arm]=dict(ns=ns,checksum=digest,accepted=hits,calls=n,ru_maxrss=rss)
        assert pair['rust']['checksum']==pair['k']['checksum']
        print(pair,flush=True)
        pairs.append(pair)
    Path('baseline.json').write_text(json.dumps(dict(workload='direct mixed format 7',pairs=pairs,**pins(rust,laser)),indent=2)+'\n')

if __name__=='__main__':
    library()
    vectors()
    if 'bench' in sys.argv:
        benchmark()
        sys.exit()
    portable()
    mutations()
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
