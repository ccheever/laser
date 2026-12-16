"""Run a focused three-arm replay on a mutated copy, including its transitive callees."""
from pathlib import Path
import re,sys,os,subprocess,hashlib,shutil
from functools import cache
def subset(name,fast=False):
    files=Path("modules").read_text().split()
    impl=Path(name).read_text()
    funcs=re.findall(r'fn (cc_\w+)\(',impl)
    full='\n'.join(Path(p).read_text() for p in files)+'\n'+subprocess.check_output(['python3','oracle/replay.py'],text=True)
    full=re.sub(r'(?m)^from .*\n|^@export_abi\n','',full)
    entries={}
    for s in re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum) )',full):
        m=re.match(r'(?:pub )?\w+ (\w+)',s)
        if m: entries[m[1]]=s
    def deps(want):
        done=set()
        while want-done:
            for n in list(want-done):
                done.add(n)
                want.update(set(re.findall(r'\b\w+\b',entries[n]))&entries.keys())
        return want
    tests={n for n in entries if n.startswith('test_cc_') and deps({n}).intersection(funcs)}
    assert tests, name
    if fast:
        # Keep the first fixed vector testing each routine. A survivor
        # must also pass the full transitive replay for this module.
        covered=set()
        sample=set()
        for n in entries:
            if n not in tests: continue
            hits=deps({n}).intersection(funcs)
            if hits-covered: sample.add(n)
            covered.update(hits)
        tests=sample
    need=deps(tests)
    return '\n'.join(s for n,s in entries.items() if n in need)
@cache
def inputs():
    files={p:p for p in ("modules","oracle/mutate.py","oracle/parity.py",
                         "oracle/km.sh","oracle/replay.py")}
    files.update({p:p for p in Path("modules").read_text().split() if p.startswith("vendor/")})
    files.update(laser=shutil.which(os.environ["LASER"]),kmutate=shutil.which("kmutate"))
    return {name:hashlib.sha256(Path(path).read_bytes()).hexdigest() for name,path in files.items()}

def digest(name):
    import json
    # The generated subset includes the committed vectors and the
    # transitive shared code used by this file, in declaration order.
    h=hashlib.sha256(json.dumps([os.environ["K_PIN"],inputs()],sort_keys=True).encode())
    for data in (Path(name).read_bytes(),subset(name).encode()):
        h.update(b'\0'+data)
    return h.hexdigest()

if __name__=="__main__":
    from parity import test
    p=Path(os.environ["TMPDIR"])/f"trial{os.getpid()}.lsrk"
    p.write_text(subset(sys.argv[1],"--fast" in sys.argv))
    test(p)
