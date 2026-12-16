"""Build the portable test graph, replay Rust outputs and check native integration."""
import json, os, re, shutil, subprocess as sp, sys
from pathlib import Path
sys.path.insert(0, str(Path('../oracle').resolve()))
from pins import pins

root = Path.cwd()
mode = sys.argv[1] if len(sys.argv)>1 else 'all'
laser = Path(os.environ['LASER']).resolve()
rust = Path(os.environ['RUST_TREE']).resolve()
src = rust/'engine/core-plan/src/state'
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cp_windows'
work.mkdir(parents=True,exist_ok=True)
os.environ['TMPDIR']=str(work)
identity = pins(rust,laser)
assert identity['compiler']==os.environ.get('K_PIN',identity['compiler'])
rungs = {'1':[], '2':[], '3':[]}
evidence = dict(**identity,rungs=rungs)

def run(r,*args,mutation=None):
    cmd=' '.join(map(str,args)).replace(str(laser),'$LASER').replace(str(root),'$PORT')
    p=sp.run(args,cwd=work,text=True,stdout=sp.PIPE,stderr=sp.STDOUT)
    log=p.stdout
    row=dict(command=cmd,exit=p.returncode)
    rungs[str(r)].append(row)
    if m:=re.search(r'(\d+)/(\d+) (?:CheckIr sites approved|sites Lean-certified)|LEAN (\d+)/(\d+)',log):
        a,b=[int(x) for x in m.groups() if x]
        row.update(approved=a,residual=b-a)
    if mutation: row.update(mutation=mutation)
    print(row,flush=True)
    if p.returncode and not mutation:
        row['error']=log[-2500:].replace(str(work),'$BUILD')
        raise RuntimeError(row)
    if len(args)>1 and args[1]=='test':
        result=json.loads(log)
        entry,=result['entries']
        assert entry['path']==args[2] and entry['status']=='complete',result
        row.update(passed=result['passed'],failed=result['failed'])
        if mutation:
            assert p.returncode==1 and result['failed'] and not result['ok'],result
        else:
            assert result['ok'] and result['passed'] and not result['failed'],result
    return log

def oracle():
    original=(src/'list/generations.rs').read_text()
    seed=re.search(r'retired: vec!(\[.*?\])',original)[1]
    dest=work/'state/list'
    dest.mkdir(exist_ok=True,parents=True)
    (dest/'generations.rs').write_text(original+'\nconst SEED:[u32;2]='+seed+';\n'+Path('oracle/mounts.rs').read_text())
    shutil.copy('oracle/oracle.rs',work)
    run(2,'rustc','--edition=2021','-O','oracle.rs')
    rows=run(2,'./oracle')
    file=Path('oracle/vectors.txt')
    if mode=='harvest': file.write_text(rows)
    assert file.read_text()==rows
    rungs['2'][-1].update(vectors=len(rows.splitlines()))
    return rows

def replay(rows):
    walk='fn cp_windows_expected_walk(i: u32) -> u64:\n'
    live=''
    j=0
    text='\npub fn test_cp_windows_next() -> u32:\n\tfacets no_gc\n'
    for i,row in enumerate(rows.splitlines(),1):
        if row.startswith('walk '):
            walk+=f'\tif i=={j}: return {row.split()[1]}\n'
            j+=1
            continue
        tag,x,y=row.split()
        if tag=='live':
            live+=f'\tif cp_windows_generation(live:, slot: {x})!={y}: return {i+10}\n'
            continue
        assert tag=='next'
        text+=f'\tif cp_windows_next({x})!={y}: return {i}\n'
    return text+'\treturn 0\n'+walk+'\treturn 0\n'+Path('oracle/mounts.lsrk').read_text().replace('\t// EXPECT LIVE',live)

def bench():
    original=(src/'list/generations.rs').read_text()
    step=re.search(r'match self.retired.pop\(\).*?\n        }',original,re.S)[0]
    (work/'step.rs').write_text(step)
    shutil.copy('oracle/bench.rs',work)
    run(2,'rustc','--edition=2021','-O','bench.rs','-L','abi','-lstatic=windows')
    pairs=[]
    for i in range(7):
        pair={}
        for name in (['rust','k'] if i%2==0 else ['k','rust']):
            code='import resource,subprocess;print(subprocess.check_output(["./bench","'+name+'"],text=True).strip(),resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
            ns,total,rss=map(int,sp.check_output([sys.executable,'-c',code],cwd=work).split())
            pair[name]=dict(ns=ns,checksum=total,ru_maxrss=rss)
        assert pair['k']['checksum']==pair['rust']['checksum']
        pairs.append(pair)
        print(pair,flush=True)
    Path('baseline.json').write_text(json.dumps(dict(**identity,workload='1M next generations',pairs=pairs),indent=2)+'\n')

def main():
    source='\n'.join(Path(f).read_text() for f in Path('join.txt').read_text().splitlines() if f!='owner.lsrk')
    (work/'mount.lsrk').write_text(Path('generations.lsrk').read_text()+Path('owner.lsrk').read_text())
    run(1,laser,'build','mount.lsrk','--owner','CpWindowsMounts','--symbol-prefix','cp_CpWindowsMounts_','--release','--lean','--emit-abi','abi','--static-lib','abi/libmount.a')
    (work/'windows.lsrk').write_text(source)
    run(1,laser,'build','windows.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libwindows.a')
    if mode=='bench': return bench()
    tests=replay(oracle())
    (work/'suite.lsrk').write_text(source+tests)
    run(1,laser,'verify','suite.lsrk','--lean')
    run(2,laser,'test','suite.lsrk','--json')
    count=rungs['2'][-1]['passed']
    run(1,laser,'build','suite.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152','-o','suite.wasm')
    assert int(run(2,'node',root/'oracle/wasm.js'))==count
    rungs['2'][-1].update(passed=count)
    if mode=='harvest': return
    for before,after in [('candidate==0','candidate==1'),('children.len-1-i','i'),('tag==0 and','tag==1 and')]: 
        assert source.count(before)==1
        (work/'fault.lsrk').write_text(source.replace(before,after)+tests)
        run(2,laser,'test','fault.lsrk','--json',mutation=[before,after])

    if mode=='all':
        from adapter.integrate import execute
        execute(rust,work,rungs['3'])

if __name__=='__main__':
    try: main()
    finally:
        if mode in ('all','replay'): Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
