from pathlib import Path
import os,subprocess as sp,sys,hashlib,json
from check import join,tests,lit,root,work,laser,native
from admission_cases import recorded,cases

def subject():
    return join()+tests(recorded("guidance"))+cases(lit)
def trial():
    body=subject()
    total=body.count("pub fn test_")
    folder=Path(os.environ["KMUTATE_ROOT"])
    (folder/"mutant.lsrk").write_text(body)
    (folder/"types.lsrk").write_bytes((work/"types.lsrk").read_bytes())
    sp.run([laser,"build","mutant.lsrk","--lean","--release","--target=wasm32","-o","mutant.wasm"],check=True,env=native)
    sp.run(["node","oracle/wasm.js","mutant.wasm",str(total)],check=True)

def sweep():
    parent=root.parent
    os.environ["ADMISSION_PARENT"]=str(parent)
    for path in Path("order").read_text().splitlines():
        if "/" in path or path=="providers.lsrk": continue
        name=Path(path).stem
        log=work/(name+".mutations")
        cmd=["kmutate",path,"--root",".","--run","python3 -B oracle/mutate.py trial","--max","5","--out",str(work/(name+".tsv"))]
        with log.open("w") as f:
            p=sp.run(cmd,stdout=f,stderr=sp.STDOUT)
        print(name,p.returncode,log.read_text()[-550:],flush=True)
        if not (work/(name+".tsv")).exists(): raise ValueError(log)
if __name__=="__main__":
    if "trial" in sys.argv: trial()
    else: sweep()
