"""Link the Contract validator in its own namespace with its original node type."""
import os, re, subprocess, hashlib, json
from pathlib import Path

def closure(paths,roots):
    declarations={}
    for p in paths:
        body=re.sub(r"^from .* import .*$","",p.read_text(),flags=re.M)
        ms=list(re.finditer(r'(?m)^((?:@\w+\n)*(?:pub )?(?:fn|record|sum|const) (\w+)\b)',body))
        for i,m in enumerate(ms):
            end=ms[i+1].start() if i+1<len(ms) else len(body)
            declarations[m[2]]=(p,body[m.start():end])
    needed=set(roots)
    pending=list(needed)
    while pending:
        _,body=declarations[pending.pop()]
        names=set(re.findall(r'\b\w+\b',re.sub(r'(?m)^\s*//.*','',body)))
        more=(names & declarations.keys())-needed
        needed.update(more)
        pending.extend(more)
    selected=[v for k,v in declarations.items() if k in needed]
    return sorted({p for p,_ in selected}),"\n".join(v for _,v in selected)

def source():
    base=Path("vendor/base")
    cli=Path("vendor/contract")
    paths=[base/(name+".lsrk") for name in ["fields","text","number","json"]]
    paths+=sorted((cli/"grants").glob("*.lsrk"))
    paths+=[cli/(name+".lsrk") for name in ["tree","widgets","auth"]]
    paths.append(Path("oracle/adapter/manifest.lsrk"))
    return closure(paths,["at_distribution_manifest"])[1]

def build(work,env):
    src=source()
    (work/"manifest_provider.lsrk").write_text(src)
    cmd=["build","manifest_provider.lsrk","--symbol-prefix","at_manifest_","--release","--lean","--static-lib","libmanifest_provider.a","--emit-abi","abi"]
    p=subprocess.run([env["LASER"],*cmd],cwd=work,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if p.returncode: print(p.stdout[:1200])
    p.check_returncode()
    a,n=map(int,re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",(work/"abi/manifest_provider.rs").read_text()).groups())
    result=dict(command="laser "+" ".join(cmd),approved=a,residual=n-a,sha256=hashlib.sha256(src.encode()).hexdigest())
    print(result,flush=True)
    return result
