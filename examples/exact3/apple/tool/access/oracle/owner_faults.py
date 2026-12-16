"""Check that real fixture rows distinguish five faults at group boundaries."""
import hashlib,json,os,re,subprocess
from pathlib import Path
import check,devices,joined,plans

def altered(source,fn,old,new):
    start=source.index("pub fn "+fn+"(")
    end=source.index("\n\n", start)
    body=source[start:end]
    assert body.count(old)==1
    return source[:start]+body.replace(old,new)+source[end:]

def run():
    check.join()
    cases=plans.cases(check)+devices.cases(check)
    source=joined.graph(check)+cases
    total=cases.count("pub fn test_")
    runner=check.parent/"admission/oracle/wasm.js"
    edits=[
        ("at_selection_alerts","if bindings[at]!=0","if bindings[at]==0","plan"),
        ("at_selection_test_identifiers","id: 11","id: 12","plan"),
        ("at_check_ios_plan","facets fuel","facets fuel\n\tif p.len>0: return 0","plan"),
        ("at_simulator_tree","which==0","which==9","document"),
        ("at_simulator_tree_in","error: 3","error: 0","document"),
    ]
    record=Path("owner-mutations.json")
    key=hashlib.sha256(source.encode()+check.compiler.encode()+runner.read_bytes()+
                       Path(__file__).read_bytes()+(check.work/"types.lsrk").read_bytes()).hexdigest()
    if record.exists():
        old=json.loads(record.read_text())
        if old["identity"]==key and len(old["refused"])==len(edits):
            print("Verified cached owner mutations",len(edits))
            return
    results=[]
    for fn,old,new,group in [("control","","",""),*edits]:
        code=altered(source,fn,old,new) if group else source
        (check.work/"fault.lsrk").write_text(code)
        check.run(fn+"_build",[check.laser,"build","fault.lsrk","--release","--lean","--target=wasm32","-o","fault.wasm"])
        log,row=check.run(fn,["node",runner,"fault.wasm",str(total)],allow=bool(group))
        if not group:
            assert int(log.split()[0])==total
            row["passed"]=total
            continue
        match=re.search("Error: (laser_test_access_"+group+"_[0-9]+)\\n",log)
        assert row["exit"]==1 and match,log[-500:]
        print(fn,match[1])
        results.append(dict(function=fn,was=old,became=new,refused_by=match[1]))
    assert check.compiler==subprocess.check_output([check.laser,"--version"],text=True).strip()
    (check.work/record).write_text(json.dumps(dict(identity=key,compiler=check.compiler,refused=results,
                                   control=total,command="./check.sh faults"),indent=2)+"\n")

if __name__=="__main__": run()
