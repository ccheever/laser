import sys
targets=sys.argv[1:]
if __name__=="__main__": sys.argv=sys.argv[:1]
import extended as e
import fault_run as f
from pathlib import Path
import json, os, sys, csv

def sweep(stem):
    name=stem+".lsrk"
    tests=Path("oracle",stem+"-tests.lsrk").read_bytes()
    src=e.units[name]
    header=b""
    files={name:Path(name).read_bytes(),"wasm.cjs":Path("../oracle/wasm.cjs").read_bytes()}
    for line in files[name].splitlines(True):
        if line.startswith(b'from "'):
            module=line.split(b'"')[1].decode()
            files[module]=e.deps[module]
    if stem=="sink":
        header=Path("clock.lsrk").read_bytes()
        tests=(e.work/"tests").read_bytes()
    if stem=="executor":
        header=Path("clock.lsrk").read_bytes()+e.units["sink.lsrk"]
        files.update({k:v for k,v in e.deps.items() if k in ("update_source.lsrk","display_update.lsrk","device_fault.lsrk")})
        header=b''.join(line for line in Path("sink.lsrk").read_bytes().splitlines(True) if line.startswith(b'from "'))+header
    if stem=="mode": header=Path("../core/timing.lsrk").read_bytes()
    files.update(prefix=header,tests=f.test_exports(tests))
    cmds=f.commands("cat "+name+" prefix tests > mutated.lsrk && " if stem!="executor" else "cat prefix "+name+" tests > mutated.lsrk && ")
    if stem in ("mode","sink"):
        cmds=f.commands('grep "^from " '+name+' > mutated.lsrk && cat prefix >> mutated.lsrk && grep -v "^from " '+name+' >> mutated.lsrk && cat tests >> mutated.lsrk && ')
    key="clock/"+stem
    path=Path("oracle",stem+"-sweep.json")
    if path.exists():
        item=json.loads(path.read_text())
        if f.matches(key,item,files,cmds):
            f.reuse(key,item)
            return item
    data,bad=f.campaign(key,name,files,cmds)
    print(name,bad,flush=True)
    data["equivalent"]=bad
    path.write_text(json.dumps(data,indent=2)+"\n")
    return data

if __name__=="__main__":
    for name in targets: sweep(name)
