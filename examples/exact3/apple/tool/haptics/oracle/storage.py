"""Exercise internal storage refusals without exhausting the host."""
import json
import re
import shutil
from pathlib import Path
from check import evidence, laser, run, work
from mutate import inputs

def exercise():
    source,_=inputs()
    for p in Path("vendor/base").glob("*.lsrk"):
        shutil.copyfile(p,work/p.name)
    tests=Path("oracle/storage.lsrk").read_text()
    count=tests.count("pub fn test_")
    # Inject failures at the producer. Leave the caller's guards intact
    # in the control and change just one in each negative control.
    seeds=[
        ("reservation","not validation.fill(bytes.len,0)","false"),
        ("validation","if n<=0: return false","if false: return false"),
        ("row","if not at_haptics_insert(edit rows:, log: text, row:): return false",
               "if not at_haptics_insert(edit rows:, log: text, row:): return true"),
    ]
    for case,a,b in [("control",None,None),*seeds]:
        program=source
        if a:
            assert program.count(a)==1,a
            program=program.replace(a,b)
        program=program.replace("validation.fill(bytes.len,0)","at_haptics_test_reserve(edit validation:, bytes:)")
        program=program.replace("var normalized: Arena[u8]","if src.len==3: return 0\n\tvar normalized: Arena[u8]")
        program=program.replace("if not rows.push(row):","if row.size==7: return false\n\tif not rows.push(row):")
        (work/"storage.lsrk").write_text(program+"\n"+tests)
        build,compiled=run([laser,"build","storage.lsrk","--target=wasm32","--lean","--release","-o","storage.wasm"],"storage_build")
        ok,total=map(int,re.search(r"LEAN (\d+)/(\d+)",build).groups())
        compiled.update(approved=ok,residual=total-ok)
        log,row=run(["node",Path("oracle/wasm.js").resolve(),"storage.wasm",str(count)],"storage_"+case,work,case=="control")
        if case=="control":
            row["passed"]=int(log.split()[0])
            assert row["passed"]==count
        else:
            failed=re.search(r"Error: (laser_test_\w+)",log)
            assert failed and failed[1]=="laser_test_haptics_"+case+"_failure",log[-650:]
            row.update(mutation=a,refused_by=failed[1])
    print("Storage failure cases",count,"faults refused",len(seeds),flush=True)

if __name__=="__main__":
    try: exercise()
    finally: (work/"storage.json").write_text(json.dumps(evidence,indent=2)+"\n")
