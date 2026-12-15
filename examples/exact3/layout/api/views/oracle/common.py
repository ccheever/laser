from pathlib import Path
import json, os, platform, re, subprocess, sys
HERE=Path(__file__).resolve().parents[1]
sys.path.append(str(HERE.parent/"oracle"))
import workspace
import run as lead
from run import run, LASER, RUST
os.chdir(HERE)
OUT=workspace.OUT=lead.OUT=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"layout-views"
os.environ["TMPDIR"]=str(OUT)
OUT.mkdir(parents=True,exist_ok=True)
def suite(work,package,env):
    cmd=["cargo","test","--offline","--locked","-p",package,"--","--include-ignored"]
    log=OUT/(work.name+"-"+package+"-debug.log")
    with log.open("w") as f:
        p=subprocess.run(cmd,cwd=work,env={**os.environ,"CARGO_TARGET_DIR":str(OUT/("target-"+work.name)),**env},stdout=f,stderr=subprocess.STDOUT)
    data=log.read_text()
    if p.returncode:
        print(data[-4000:])
        p.check_returncode()
    counts=re.findall(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored",data)
    assert counts and not any(int(f)+int(i) for _,f,i in counts)
    result=dict(command=" ".join(cmd),passed=sum(int(n) for n,_,_ in counts),failed=0,ignored=0)
    print(work.name,result,flush=True)
    return result

def lib(work,env):
    data=run("cargo","build","--offline","--locked","-p","exact-layout","--message-format=json",cwd=work,env={**os.environ,**env},capture=True)
    libs={a["target"]["name"]:Path(f) for a in map(json.loads,data.splitlines()) if a["reason"]=="compiler-artifact" for f in a["filenames"] if f.endswith(".rlib")}
    return ["--edition=2021","--extern",f"exact_layout={libs['exact_layout']}",*sorted({f"-Ldependency={lib.parent}" for lib in libs.values()})]

def source(*extra):
    os.chdir(HERE.parent)
    try: return lead.join([HERE/p for p in [*(HERE/"SOURCES").read_text().split(),*extra]])
    finally: os.chdir(HERE)

def generate(name,flags,file="make",env=None):
    binary=OUT/(name+"_"+file)
    run("rustc",*flags,HERE/("oracle/"+file+".rs"),"-o",binary,cwd=RUST)
    return subprocess.check_output([binary],input=(OUT/"inputs.txt").read_bytes(),env=env)

def literal(data):
    return "".join(f"\\x{x:02x}" for x in data)
def replay(data):
    from collections import Counter
    import struct
    pos=0
    start=0
    counts=Counter()
    tests=[]
    while pos<len(data):
        header,op=struct.unpack_from("<II",data,pos)
        counts[op]+=1
        if op==12 and pos-start>3600:
            tests.append(data[start:pos])
            start=pos
        pos+=4*(1+(header&255)+(header>>8))
    assert pos==len(data)
    tests.append(data[start:pos])
    return "".join(f'\nfn test_la_views_values_{i}() -> u32:\n\tfacets fuel\n\treturn la_views_replay(b"{literal(chunk)}")\n' for i,chunk in enumerate(tests)),counts

def probe():
    return source("oracle/scroll.lsrk","oracle/replay.lsrk","oracle/project_test.lsrk","oracle/private.lsrk")
