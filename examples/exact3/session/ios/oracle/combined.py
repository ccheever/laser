"""Share a single definition for each vendor symbol at the native boundary."""
from source import joined
from fault import decls
from pathlib import Path

def combined():
    blocks={}
    for body in [joined(),joined(plan=True),joined(registry=True)]:
        for name,text in decls(body).items():
            if name in blocks:
                def code(s): return [l for l in s.splitlines() if l.strip() and not l.startswith("//")]
                assert code(blocks[name])==code(text),name
            else:
                blocks[name]=text
    return '\n'.join(blocks.values())

if __name__=='__main__':
    import os
    from workspace import work
    (work/"connected.lsrk").write_text(combined())
    (work/"registry.lsrk").write_text(joined(registry=True))
    (work/"registry-suite.lsrk").write_text(joined(registry=True)+Path('oracle/registry.txt').read_text()+Path('oracle/input-tests.lsrk').read_text())

def audit(run,report,work,laser,k_only=False):
    import hashlib,json
    registry=work/"registry.lsrk"
    complete=work/"connected.lsrk"
    registry.write_text(joined(validate=True,registry=True))
    complete.write_text(combined())
    counts=report["registry"]={}
    for source in (registry,complete):
        counts[source.stem+"_sha256"]=hashlib.sha256(source.read_bytes()).hexdigest()
    for target in ["native64","wasm32"]:
        result=json.loads(run(laser,"verify",registry,"--lean","--target="+target,"--json").stdout)
        assert result["ok"] and result["lean_certify_ok"]
        n=result["lean_approved_sites"]
        counts[target]={"approved":n,"residual":result["lean_total_sites"]-n}
    run(laser,"build",complete,"--lean","--release","--static-lib",work/"libconnected.a","--emit-abi",work)
    run(laser,"build",registry,"--lean","--release","--target=wasm32","-o",work/"registry.wasm")
    if k_only:return
    vectors=run("python3","-B","oracle/rows.py").stdout
    assert vectors==Path("oracle/registry.txt").read_text()
    suite=work/"registry-suite.lsrk"
    private=Path("oracle/input-tests.lsrk").read_text()
    suite.write_text(registry.read_text()+vectors+private)
    result=json.loads(run(laser,'test',suite,'--json').stdout)
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert result["ok"] and result["passed"]==(vectors+private).count("pub fn test_")
    wasm=work/"registry-suite.wasm"
    run(laser,"build",suite,"--lean","--release","--target=wasm32","-o",wasm)
    assert int(run("node","oracle/wasm.js",wasm).stdout.split()[-1])==result["passed"]
    counts.update(vectors=vectors.count("pub fn test_"),private=private.count("pub fn test_"),
                  wasm=result["passed"],arms=result["arms"])
    bad=work/"registry-faults.lsrk"
    mutated=work/"registry-faults.wasm"
    items=decls(suite.read_text())
    body=suite.read_text()
    defects=[("setup","completed==10","completed==11","setup"),
             ("reinstall","if not ok:","if ok:","restart_effects"),
             ("stop","if pid!=0","if pid==0","restart_effects"),
             ("read_row","key==6","key==5","read_row_0"),
             ("inputs","at==4294967296","at!=4294967296","captured"),
             ("check_input","if not regular:","if regular:","input_trace")]
    for i,(name,before,after,witness) in enumerate(defects):
        fn="ios_"+name
        test="test_ios_"+witness
        assert items[fn].count(before)==1
        fault=items[fn].replace("@export_abi\n","").replace(before,after)
        body+='\n'+(fault+'\n'+items[test].replace(test,'test_ios_seed_'+str(i))).replace(fn,"ios_bad_"+str(i))
    bad.write_text(body)
    run(laser,"build",bad,"--lean","--release","--target=wasm32","-o",mutated)
    run("node","oracle/refuse.js",mutated,str(len(defects)))
    counts["rejected"]=defects
