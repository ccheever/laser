from pathlib import Path
import hashlib, json, os, platform, re, shutil, subprocess, sys
from overlay import harvest, here
from replay import emit

root=here.parent
parent=Path(os.environ.get('DR_PARENT',root.parent))
sys.path.insert(0,str(parent/'oracle'))
from join import library,joined,import_records
from deps import deps
from tool_identity import identity, require_unchanged
env=os.environ
laser=env['LASER']
target=Path(env['CARGO_TARGET_DIR']).resolve()
work=target/'design_rows'
work.mkdir(exist_ok=True,parents=True)
env['TMPDIR']=str(work)
tree=Path(env['RUST_TREE']).resolve()
commands=[]
initial=identity()
def run(*args,cwd=work):
    args=list(map(str,args))
    commands.append(' '.join(args).replace(str(work),'$WORK').replace(laser,'$LASER'))
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (cwd/f'log{len(commands)}' if 'KMUTATE_ROOT' in env else work/f'log{len(commands)}').write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-4000:])
        sys.exit(f'{commands[-1]} returned {p.returncode}')
    return p.stdout

def source():
    inputs=[root/f for f in (root/'sources.txt').read_text().splitlines()]
    return import_records(library(extra=['number','table'])+'\n'+deps()+'\n'+'\n'.join(joined(f).expandtabs(2) for f in inputs))
def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()

def oracle():
    ref=target/'dr_ref'
    harvest(ref,tree)
    raw=work/'vectors.jsonl'
    raw.unlink(missing_ok=True)
    env['DESIGN_VECTORS']=str(raw)
    live=work/'live.tsv'
    live.unlink(missing_ok=True)
    env['DESIGN_LIVE']=str(live)
    log=run('cargo','test','--offline','--locked','-p','contract-lower','--lib','--','--test-threads=1',cwd=ref)
    rows=sorted(set(live.read_text().splitlines()))
    tests=sorted(set(r.split('\t')[0] for r in rows))
    for name in re.findall(r'test (theme::(?:rows|inherit)::tests::\w+) \.\.\. ok',log):
        assert name in tests,name
    assert len(tests)==9
    global live_tests, harvested
    harvested=int(re.search(r"test result: ok. (\d+) passed",log)[1])
    live_tests=tests
    return raw.read_text()+''.join(r.split('\t')[1]+'\n' for r in rows)

def main():
    shutil.copyfile(parent/'types.lsrk',work/'types.lsrk')
    k=source()
    (work/'rows.lsrk').write_text(k)
    if sys.argv[1:]==['bench']:
        from bench import bench
        run(laser,'build','rows.lsrk','--release','--lean','--static-lib','librows.a','--emit-abi','abi')
        return bench(run,tree,target,work,here)
    committed=here/'vectors.jsonl'
    data=oracle()
    if sys.argv[1:]==['harvest']: committed.write_text(data)
    assert data==committed.read_text(),'Rust results drifted'
    tests=emit(k,data)+'\n'+(here/'negative.lsrk').read_text()
    tests+='\n'+(here/'storage.lsrk').read_text()
    tests+='\n'+(here/'ownership.lsrk').read_text()
    tests+='\n'+(here/'calls.lsrk').read_text()
    tests+='\n'+(here/'services.lsrk').read_text()
    count=tests.count('pub fn test_cl_design_rows_')
    (work/'suite.lsrk').write_text(k+tests)
    verified=run(laser,'verify','rows.lsrk','--lean')
    good,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verified).groups())
    print('Lean',good,total,flush=True)
    run(laser,'build','rows.lsrk','--release','--lean','--static-lib','librows.a','--emit-abi','abi')
    parity=run(laser,'test','suite.lsrk','--pilot-fuel','200000000')
    print(parity,flush=True)
    all_tests=count+len(re.findall(r'^(?:pub )?fn test_',k,re.M))
    assert f'{all_tests}/{all_tests} passed' in parity and '3-arm parity' in parity and count
    from seeds import exercise
    mutations=exercise(work,laser,k,tests)
    commands.append('$LASER test faults.lsrk --pilot-fuel 200000000')
    print(mutations,'targeted mutations refused on three arms',flush=True)
    run(laser,'build','suite.lsrk','--release','--lean','--target=wasm32','-o','suite.wasm')
    shutil.copyfile(here/'wasm.js',work/'wasm.js')
    print(run('node','wasm.js',count))
    from overlay import integrated
    counts=integrated(run,work,target,tree)
    from samples import sample
    sweep=sample(root,work,sys.argv[1:]==['sweep'])
    report=dict(initial,rung3=counts,host=platform.platform(),rustc=run('rustc','--version').strip(),
        rung1=dict(approved=good,residual=total-good,sha256=digest(k)),
        rung2=dict(oracle_tests=harvested,embedded_tests=live_tests,
                   refused=mutations,kmutate=sweep,suite_sha256=digest(k+tests),
                   vectors=len(data.splitlines()),sha256=digest(data),three_arm=all_tests,wasm=count),
        commands=commands)
    require_unchanged(initial,'design rows')
    (root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__': main()
