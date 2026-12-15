import os, sys, re, json, shutil, subprocess, shlex
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from source import source
from replay import suite
sys.path.append(str(Path('../oracle').resolve()))
from pins import pins

root=Path.cwd()
laser=Path(os.environ['LASER']).resolve()
rust=Path(os.environ['RUST_TREE']).resolve()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'lists'
work.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(work)
os.environ['CARGO_PROFILE_TEST_DEBUG']='0'
os.environ['CARGO_PROFILE_RELEASE_LTO']='false'
evidence=dict(**pins(rust,laser),rungs={'1':[],'2':[],'3':[]})
if 'K_PIN' in os.environ: assert evidence['compiler']==os.environ['K_PIN']

def run(r,*args,refuse=False,**fields):
    cmd=shlex.join(list(map(str,args))).replace(str(laser),'$LASER').replace(str(root),'$PORT')
    if args[0]=='rustc' and 'public.rs' in args: cmd='rustc --edition=2021 -O public.rs -L abi -lstatic=cplists --extern exact_core_plan=$RLIB $CARGO_DEPENDENCY_PATHS'
    result=subprocess.run(args,cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    log=result.stdout
    row=dict(command=cmd,exit=result.returncode,**fields)
    evidence['rungs'][str(r)].append(row)
    if m:=re.search(r'(\d+)/(\d+) (?:CheckIr sites approved|sites Lean-certified)|LEAN (\d+)/(\d+)',log):
        a,b=[int(x) for x in m.groups() if x]
        row.update(approved=a,residual=b-a)
    if m:=re.search(r'(\d+)/(\d+) passed',log):
        row.update(passed=int(m[1]),total=int(m[2]))
    if refuse:
        row['refused']=bool(result.returncode and m and int(m[1])<int(m[2]))
    print(row,flush=True)
    if (refuse and not row['refused']) or (not refuse and result.returncode):
        print(log[-3000:])
        row['error']=log[-2000:].replace(str(work),'$BUILD')
        raise RuntimeError(cmd)
    return log

def margins():
    c=rust/'engine/core-plan'
    inputs=sorted({s for f in c.rglob('*.rs') for s in re.findall('reach-margin="([^"]*)"',f.read_text().replace(chr(92)+'"', '"'))})
    assert inputs
    (work/'inputs').write_text('\n'.join(inputs)+'\n')
    (work/'original.rs').write_bytes((c/'src/lists/margin.rs').read_bytes()+Path('oracle/words.rs').read_bytes())
    shutil.copy('oracle/margin.rs',work)
    run(2,'rustc','--edition=2021','-O','margin.rs','-L','abi','-lstatic=cplists')
    if 'bench' in sys.argv:
        pairs=[]
        for i in range(7):
            row={}
            for arm in (['rust','k'] if i%2==0 else ['k','rust']):
                code='import subprocess,resource;print(subprocess.check_output(["./margin","'+arm+'"],text=True).strip(),resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
                ns,checksum,count,rss=map(int,subprocess.check_output([sys.executable,'-c',code],cwd=work).split())
                row[arm]=dict(ns=ns,checksum=checksum,calls=count,ru_maxrss=rss)
            assert row['rust']['checksum']==row['k']['checksum']
            print(row,flush=True)
            pairs.append(row)
        Path('baseline.json').write_text(json.dumps(dict(workload='margin parse and resolve',pairs=pairs,**pins(rust,laser)),indent=2)+'\n')
        return
    rows=run(2,'./margin','vectors',fixtures=inputs)
    assert rows==Path('oracle/margin.tsv').read_text()
    n,rejected=map(int,run(2,'./margin','generated').split())
    assert n>=1000000 and 0<rejected<n
    evidence['rungs']['2'][-1].update(compared=n,rejected=rejected)

def audit():
    # Build the generated entry points with a fault before the FFI call.
    # The observer compares outputs as well as status (zero means success).
    abi=(work/'abi/lists.rs').read_text()
    pattern=r'pub fn cp_\w+\([^\n]*? -> Result<[^\n]*?\{'
    instrumented,n=re.subn(pattern,lambda m:m[0]+'''
    if std::env::var_os("CP_LIST_SKIP").is_some(){return Ok(Default::default());}
''',abi)
    assert n>0
    (work/'audit_ffi.rs').write_text(instrumented)
    shutil.copy('oracle/adapter/audit.rs',work)
    run(2,'rustc','--edition=2021','-O','audit.rs','-L','abi','-lstatic=cplists')
    assert run(2,'./audit',entries=n).strip()==f'{n} 0'
    result=subprocess.run(['./audit'],cwd=work,env=dict(os.environ,CP_LIST_SKIP='1'),capture_output=True,text=True)
    evidence['rungs']['2'].append(dict(command='CP_LIST_SKIP=1 ./audit',exit=result.returncode,refused_entries=n))
    assert result.returncode!=0 and result.stdout.strip()==f'{n} {n}'

def chains():
    shutil.copy('oracle/chains.rs',work)
    run(2,'rustc','--edition=2021','-O','chains.rs','-L','abi','-lstatic=cplists')
    lines=run(2,'./chains').splitlines()
    sizes=[int(line.split()[0]) for line in lines]
    assert sizes and max(sizes)>=32000
    evidence['rungs']['2'][-1].update(chains=len(lines),largest=max(sizes),cycle_and_range_refusals=len(lines)*2)

def portable():
    from traces import replay,unpack,calls
    from advice import advice_suite
    cases=unpack()
    tests=source()+suite()+advice_suite()+Path('oracle/private.lsrk').read_text()+replay(cases)
    total=tests.count('pub fn test_cp_')
    (work/'suite.lsrk').write_text(tests)
    run(1,laser,'verify','suite.lsrk','--lean')
    run(2,laser,'test','suite.lsrk','--pilot-fuel','200000000',plans=len(cases),replies=sum(1 for c in cases for q in calls(c)),
        margin_vectors=len(Path('oracle/margin.tsv').read_text().splitlines()),advice_rows=len(Path('oracle/advice.tsv').read_text().splitlines()))
    assert evidence['rungs']['2'][-1]['passed']==total
    run(1,laser,'build','suite.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152','-o','suite.wasm')
    assert run(2,'node',root/'oracle/wasm.js','suite.wasm',passed=total).strip()==f'{total} tests passed'

def mutations():
    from mutations import seed,results,command
    from audit_faults import check, faults as cases
    faults=work/'mutations'
    faults.mkdir(exist_ok=True)
    reports=[check(name) for name in cases]
    for name in Path('join.txt').read_text().splitlines():
        if name.startswith('vendor/'):continue
        stem=Path(name).stem
        exit_code=seed(stem,faults)
        row=results(stem,faults/(stem+'.tsv'))
        reports.append(dict(command=shlex.join(command(stem)),exit=exit_code,**row))
        print(row,flush=True)
    return reports

def native():
    from traces import traces,unpack,calls
    observed=traces(work/'traces')
    shutil.copy('oracle/replay.rs',work)
    run(2,'rustc','--edition=2021','-O','replay.rs','-L','abi','-lstatic=cplists')
    plans,replies,bad=map(int,run(2,'./replay').split())
    evidence['rungs']['2'][-1].update(plans=plans,replies=replies,mismatches=bad)
    assert observed==unpack() and len(observed)==plans and not bad

def library():
    from project import dependencies
    base=Path(os.environ.get('CP_BASE_DIR','../../../base'))
    for path in Path('vendor/base/006').rglob('*.lsrk'):
        assert path.read_bytes()==(base/'snapshot/006'/path.name).read_bytes()
        print(path,'snapshot 006')
    assert dependencies()==Path('vendor/geometry.lsrk').read_text()
    program=source()
    declarations=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_]\w*)',program,re.M)
    duplicates=sorted({name for name in declarations if declarations.count(name)>1})
    assert not duplicates, duplicates
    (work/'lists.lsrk').write_text(program)
    run(1,laser,'build','lists.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcplists.a')

def main():
    from integrate import execute,collect,stock
    from advice import public
    library()
    margins()
    if 'bench' in sys.argv:return
    audit()
    chains()
    public(rust,work,run,evidence['rungs']['2'])
    portable()
    if 'portable' in sys.argv:return
    # Finish all primary Laser invocations before starting the private
    # mutation caches. Two mutators can run alongside the two Cargo jobs.
    with ThreadPoolExecutor(max_workers=1) as pool:
        campaign=pool.submit(mutations)
        stock(rust,work)
        execute('probe',rust,work)
        native()
        execute('adapter',rust,work)
        ok=collect(work,evidence)
        evidence['rungs']['2'].extend(campaign.result())
    if not ok:raise SystemExit(1)

if __name__=='__main__':
    try:
        main()
    finally:
        if 'bench' not in sys.argv and 'portable' not in sys.argv:
            Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
