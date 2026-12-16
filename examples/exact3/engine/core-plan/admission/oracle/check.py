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

def run(r,*args,cwd=None,label=None,**options):
    print(label or clean(shlex.join(list(map(str,args)))), flush=True)
    proc=subprocess.run(args,cwd=cwd or work,capture_output=True,text=True,**options)
    row=dict(command=label or clean(shlex.join(list(map(str,args)))),exit=proc.returncode)
    evidence['rungs'][str(r)].append(row)
    if proc.returncode:
        row['error']=clean((proc.stdout+proc.stderr)[-1500:])
        raise RuntimeError(row)
    m=re.search(r'(\d+)/(\d+) (?:CheckIr sites approved|sites Lean-certified)',proc.stdout+proc.stderr)
    if m:
        row['approved']=int(m[1])
        row['residual']=int(m[2])-int(m[1])
    if r==1 and 'Lean CheckIr (no sites)' in proc.stdout+proc.stderr:
        row.update(approved=0,residual=0)
    elif r==1 and not m:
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
        label='rustc -O -Cpanic=abort --edition=2021 '+('--cfg exact_tier2_text ' if name=='selection.rs' else '')+name+' -L abi -lstatic=cpadm $CARGO_LIBS')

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

    original=(rust/'engine/core-plan/src/inspection.rs').read_text()
    section=original[original.index('    for r in &p.routes {'):original.index('    let nodes = p.nodes.len();')]
    (work/'route.rs').write_text('{'+section+'}')
    compile_rs('inspection.rs',libs,['exact_core_plan'])
    p,row=run(2,'./inspection')
    row['routes']=int(p.stderr)
    assert row['routes']>=1000000
    compare('inspection.vec',p.stdout)

    lookup(libs)
    instructions(libs)
    repairs(libs)

def repairs(libs):
    text=(rust/'engine/core-plan/src/lists.rs').read_text().split('fn repairs()',1)[1].split('.into_iter()',1)[0]
    names=re.findall(r'\(\s*"((?:value\.prop|list)\.[^"]+)"',text)
    assert len(names)==32,len(names)
    names+=['list.window-slot','node.List','node.Lists','','héllo','other']
    (work/'repairs.rs').write_text(json.dumps(names,ensure_ascii=False))
    shutil.copy('oracle/adapter/reason.rs',work/'repair_body.rs')
    compile_rs('reason.rs',libs,['exact_core_plan'])
    p,row=run(2,'./reason')
    row.update(compared=int(p.stdout),repair_keys=32)
    assert row['compared']==12288

def instructions(libs):
    original=(rust/'engine/core-plan/src/inspection.rs').read_text()
    section=original[original.index('                if i.operand >= 1 << 24'):original.index('                for prefix in ["send", "completion"]')]
    section=section.replace('let kind = sources.kind(p.str(name));','')
    site=original[original.index('                    if matches!(kind, "modules"'):].split('{',1)[0]
    (work/'send.rs').write_text('{'+section+site+'{ result|=64; }}')
    compile_rs('instructions.rs',libs,['exact_core_plan','exact_plan'])
    p,row=run(2,'./instructions')
    row.update(compared=4096*len(p.stdout.splitlines()))
    compare('instructions.vec',p.stdout)

def lookup(libs):
    original=(rust/'engine/core-plan/src/lib.rs').read_text()
    section=original[original.index('    fn target_lookup'):original.index('    pub fn admit(self')]
    (work/'target.rs').write_text('impl Links {\n'+section+'}\n')
    names=re.findall(r'"([a-zA-Z.]+)"',section)
    names+=['command.'+s for s in re.findall(r'"(\w+)"',original.split('fn appkit_command')[1].split('}')[0])]
    names+=['command.setRootFontSize','table.resource_pages','style.visibility','other','']
    (work/'lookup_names.rs').write_text(json.dumps(sorted(set(names))))
    compile_rs('lookup.rs',libs,['exact_core_plan'])
    p,row=run(2,'./lookup')
    row.update(generated=int(p.stderr),trace_rows=len(p.stdout.splitlines()))
    assert row['generated']>=1000000
    compare('lookup.vec',p.stdout)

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

def harvested():
    from cases import cases
    cmd='cargo test --offline --locked --no-run --message-format=json -p exact-core-plan -p exact-engine-origin'
    p,_=run(2,*cmd.split(),cwd=rust)
    from container import containers
    libs=libraries(p.stdout)
    cases(work,rust,run,libs,compare,evidence)
    containers(work,rust,laser,run,libs)

def mutation_results(path,row):
    with path.open() as file: rows=list(csv.DictReader(file,delimiter='\t'))
    row.update(tried=len(rows),refused=sum(x['result']=='refused' for x in rows))
    print(row,flush=True)
    assert rows and row['refused']==len(rows),path

def mutation_commands():
    # Only the unchanged upstream core file is outside this group's sweep.
    for f in Path('join.txt').read_text().splitlines():
        if f.startswith('vendor/'): continue
        name=Path(f).stem
        limit=['--max','12'] if name in ('inspection','lookup','entry','findings','instructions','reason') else []
        yield f,['kmutate',f,'--root','.',*limit,'--run','python3 -B oracle/mutant.py','--out',work/(f+'.tsv')]

def mutations():
    for f,cmd in mutation_commands():
        path=cmd[-1]
        path.unlink(missing_ok=True)
        env=dict(os.environ,FAULT=Path(f).stem,CP_ADMISSION_TYPES=str(root.parent/'types.lsrk'),CP_ADMISSION_LISTS=str(root.parent/'lists/advice.lsrk'))
        p,row=run(2,*cmd,cwd=root,env=env)
        row.update(file=f)
        mutation_results(path,row)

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
    from audit import audit
    from integration import suites, native_title
    audit(work,run,evidence)
    portable()
    harvested()
    mutations()
    try:
        suites(rust,work,evidence,clean)
        native_title(rust,work,evidence,clean)
    finally:
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
