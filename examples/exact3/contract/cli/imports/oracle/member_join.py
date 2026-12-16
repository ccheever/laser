import re,shutil
from group_runner import work,repo,evidence,run,laser

def member_join():
    syntax=repo/'vendor/contract/syntax'
    shared=(syntax/'shared.lsrk').read_text()
    none=re.search(r'^const CS_NONE:.*',shared,re.M)[0]
    copy=re.search(r'^fn cs_bytes\b.*(?:\n[ \t].*)*',(syntax/'lex/lib.lsrk').read_text(),re.M)[0]
    provider=(syntax/'members/members.lsrk').read_text()
    deps=re.sub(r'(?m)^ +',lambda m:'\t'*(len(m[0])//2),'\n'.join([none,copy,provider]))
    body=(repo/'member_join.lsrk').read_text()
    cases=(repo/'member_join_test.lsrk').read_text()
    (work/'binding.lsrk').write_text(deps+body)
    (work/'binding_test.lsrk').write_text(deps+body+cases)
    build=run(1,'binding_build',[laser,'build','binding.lsrk','--lean','--release',
                           '--emit-abi','abi','--static-lib','libbinding.a'])
    sites=re.search(r'(\d+)/(\d+) CheckIr sites approved',build)
    if sites:
        evidence['rungs']['1'][-1].update(approved=int(sites[1]),residual=int(sites[2])-int(sites[1]))
    run(2,'binding_tests',[laser,'test','binding_test.lsrk'])
    names=re.findall(r'^pub fn (test_cli_\w+)\(\) -> bool:',cases,re.M)
    args=[arg for name in names for arg in ('--wasm-export','laser_'+name)]
    run(1,'binding_wasm_build',[laser,'build','binding_test.lsrk','--lean','--release','--target=wasm32',
                              *args,'-o','binding.wasm'])
    out=run(2,'binding_wasm',['node',repo.parent/'shared/oracle/wasm.js','binding.wasm',*names])
    assert out.splitlines()==names
    evidence['rungs']['2'][-1]['passed']=len(names)

if __name__=='__main__': member_join()

def audit_binding():
    import csv
    folder=work/'binding-audit'
    folder.mkdir(exist_ok=True)
    source=(repo/'member_join.lsrk').read_text()
    a,b=(work/'binding_test.lsrk').read_text().split(source)
    (folder/'provider.txt').write_text(a)
    (folder/'cases.txt').write_text(b)
    (folder/'member_join.lsrk').write_text(source)
    path=work/'binding-audit.tsv'
    command='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat provider.txt member_join.lsrk cases.txt > test.lsrk && exec "$LASER" test test.lsrk'
    run(2,'audit_binding',['kmutate','member_join.lsrk','--root','.', '--jobs','2','--max','2',
                          '--seed','1','--timeout','300','--out',path,'--run',command],cwd=folder,exits=(0,1))
    rows=list(csv.DictReader(path.open(),delimiter='\t'))
    evidence['rungs']['2'][-1]['mutations']=rows
    print(rows)
    assert rows and all(r['result']=='refused' for r in rows)
