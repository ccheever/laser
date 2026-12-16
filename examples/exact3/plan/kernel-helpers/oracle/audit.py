"""Reproduce the additional Rust cases and the precise surviving faults."""
import hashlib, json, os, re, shutil
from pathlib import Path
from check import evidence, laser, library, replay, root, run, work
from mutations import mutants, reachable

fixtures=Path('oracle/audit')
def answers(tree):
    target=work/tree/'plan/kernel-helpers/examples/audit'
    target.mkdir(exist_ok=True)
    shutil.copyfile(fixtures/'main.rs',target/'main.rs')
    for f in ('pack.rs','analysis.rs'):
        shutil.copyfile(Path('oracle/adapter')/f,target/f)
    return run('cargo','run','--offline','--locked','-q','-p','exact-plan-kernel-helpers',
               '--example','audit',cwd=work/tree)

def audit():
    src=library()
    folder=work/'audit'
    folder.mkdir(exist_ok=True)
    os.environ['KH_DIR']=str(work)
    data=answers('stock')
    (folder/'vectors.tsv').write_text(data)
    assert data==(fixtures/'vectors.tsv').read_text()
    assert data==answers('integrated')
    rows=[s.split('\t') for s in data.splitlines()]
    private=(fixtures/'private.lsrk').read_text()
    suite=reachable(src,replay(rows)+'\n'+private)
    names=re.findall(r'(?m)^pub fn (test_kh_\w+)\(',suite)
    assert len(names)==len(rows)+len(re.findall(r"(?m)^pub fn test_kh_",private))
    (folder/'suite.lsrk').write_text(suite)
    result=run(laser,'test','suite.lsrk','--native-timeout-ms','3600000',cwd=folder)
    assert f"{len(names)}/{len(names)} passed" in result
    print(result,flush=True)
    run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
        *[x for name in names for x in ('--wasm-export','laser_'+name)],cwd=folder)
    n=int(run('node',str(root/'oracle/wasm.js'),str(len(names)),cwd=folder))
    assert n==len(names)
    refused=[]
    for old,mutant in mutants(src,rows,replay,fixtures/'mutations.tsv'):
        (folder/'mutant.lsrk').write_text(mutant)
        run(laser,'test','mutant.lsrk',cwd=folder,reject=True)
        refused.append(old)
    for old in ['end==KH_NO or errors==KH_NO','id>=kh_count(p:,t:0)']:
        assert src.count(old)==1
        (folder/'mutant.lsrk').write_text(reachable(src.replace(old,'false'),private))
        run(laser,'test','mutant.lsrk',cwd=folder,reject=True)
        refused.append(old)
    return dict(vectors=len(rows),adapter_vectors=len(rows),private=len(names)-len(rows),three_arm=n,wasm=n,refused=refused,
                runs=evidence['runs'],cwd='$WORK/audit',library_sha256=hashlib.sha256(src.encode()).hexdigest())

if __name__=='__main__':
    path=work/'evidence.json'
    main=json.loads(path.read_text())
    assert main.pop('main_pass',False)
    try:
        extra=audit()
        assert extra['library_sha256']==main['library_sha256']
        main['additional_cases']=extra
        main['pass']=True
    finally:
        path.write_text(json.dumps(main,indent=2)+'\n')
