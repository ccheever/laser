"""Run every committed case transitively using the mutated module in Wasm."""
from pathlib import Path
import os,re,subprocess,sys,tempfile
from source import joined

def decls(s):
    starts=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)',s,re.M))
    return {m[1]:s[m.start():starts[i+1].start() if i+1<len(starts) else len(s)] for i,m in enumerate(starts)}
def subset(module,data):
    all_items=decls(joined()+data)
    refs={k:set(re.findall(r'\b\w+\b',body)) & all_items.keys() for k,body in all_items.items()}
    used=set(decls(Path(module).read_text()))
    while True:
        callers={k for k in refs if refs[k] & used}
        if callers<=used: break
        used.update(callers)
    assert any(k.startswith("test_") for k in used)
    while True:
        dependencies=set.union(*(refs[k] for k in used))
        if dependencies<=used: break
        used.update(dependencies)
    return "\n".join(v for k,v in all_items.items() if k in used)
if __name__=="__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
        suite=Path(tmp)/"mutant.lsrk"
        wasm=Path(tmp)/"mutant.wasm"
        data="\n".join(p.read_text() for p in map(Path,["oracle/vectors.txt","oracle/linked.txt","oracle/private.lsrk"]) if p.exists())
        if sys.argv[1]=="registry/registry.lsrk":
            suite.write_text(joined(registry=True)+Path("oracle/registry.txt").read_text()+Path("oracle/input-tests.lsrk").read_text())
        elif sys.argv[1]=="design/plan.lsrk":
            suite.write_text(joined(plan=True)+Path('oracle/plan.txt').read_text())
        else:
            suite.write_text(subset(sys.argv[1],data))
        subprocess.run([os.environ["LASER"],"build",suite,"--target=wasm32","--lean","--release","-o",wasm],check=True)
        subprocess.run(["node","oracle/wasm.js",wasm],check=True)
