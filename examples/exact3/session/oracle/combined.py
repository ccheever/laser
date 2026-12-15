"""One private scratch graph. A repeated provider must have identical bytes."""
from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shlex
import shutil
import subprocess
import tempfile
from records import exercise


IMPORT=re.compile(r'^from "([^"]+)" import (.+)$',re.M)


def dependency(path,dest,seen):
    """Stage nested vendor imports once. Only rewrite the import paths in scratch."""
    path=path.resolve()
    if path in seen:
        return
    seen.add(path)
    name=path.name
    target=dest/name
    def resolve(match):
        child=path.parent/match[1]
        if child.is_file():
            dependency(child,dest,seen)
        return f'from "{child.name}" import {match[2]}'
    content=IMPORT.sub(resolve,path.read_text()).encode()
    if target.exists() and target.read_bytes()!=content:
        raise ValueError(f"{path} conflicts with another provider named {name}")
    target.write_bytes(content)


def module(group, dest, groups):
    name=group.name
    stage=group/"oracle/stage.py"
    if name in ("checks","sources","editing") and stage.exists():
        cwd=Path.cwd()
        try:
            os.chdir(group)
            return runpy.run_path("oracle/stage.py")["stage"](dest,"joined",{})
        finally:
            os.chdir(cwd)
    order=group/"sources.order"
    if order.exists():
        files=[group/p.strip() for p in order.read_text().splitlines() if p.strip() and not p.startswith("#")]
    else:
        files=sorted(group.glob("*.lsrk"))
    if not files:
        raise ValueError(f"{name} has no K implementation yet")
    source=[]
    seen=set()
    for f in files:
        if f.relative_to(group).parts[0]=="vendor":
            dependency(f,dest,seen)
    files=[f for f in files if f.relative_to(group).parts[0]!="vendor"]
    local={f.resolve() for f in files if f.name!="types.lsrk"}
    for f in files:
        if f.name=="types.lsrk" and f.read_bytes()==Path("types.lsrk").read_bytes():
            continue
        def relocate(match):
            path=f.parent/match[1]
            if path.resolve() in local or path.stem in groups:
                return ""
            if path.is_file():
                dependency(path,dest,seen)
            elif (group/match[1]).is_file():
                dependency(group/match[1],dest,seen)
            return f'from "{path.name}" import {match[2]}'
        source.append(IMPORT.sub(relocate,f.read_text()))
    return "\n".join(source)


def assemble(groups,dest,report):
    shutil.copyfile("types.lsrk",dest/"types.lsrk")
    imports=defaultdict(list)
    bodies=[]
    exports={}
    for name in groups:
        group=Path(name)
        stage=dest/("group_"+name)
        stage.mkdir()
        src=module(group,stage,groups)
        for f in stage.glob("*.lsrk"):
            target=dest/f.name
            if target.exists() and target.read_bytes()!=f.read_bytes():
                raise ValueError(f"{name} has conflicting dependency {target.name}")
            shutil.copyfile(f,target)
        exports[name]=re.findall(r"^pub fn (\w+)\(",src,re.M)
        body=[]
        for line in src.splitlines():
            item=IMPORT.fullmatch(line)
            if not item:
                body.append(line)
                continue
            provider,names=item.groups()
            leaf=Path(provider).name
            if leaf.removesuffix(".lsrk") in groups:
                continue
            for symbol in names.split(","):
                if symbol.strip() not in imports[leaf]:
                    imports[leaf].append(symbol.strip())
        bodies.append("// "+name+"\n"+"\n".join(body))
    src="".join(f'from "{file}" import {", ".join(names)}\n' for file,names in imports.items())
    src+="\n".join(bodies)+"\n"
    report["modules"]=exports
    report["inputs"]={f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(dest.glob("*.lsrk"))
                      if f.name not in ("records.lsrk","relay.lsrk")}
    report["sha256"]=hashlib.sha256(src.encode()).hexdigest()
    (dest/"session.lsrk").write_text(src)


def joined(groups,publish=None):
    laser=os.environ["LASER"]
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    report=dict(groups=groups,compiler_pin=os.environ["K_PIN"],commands=[],ok=False)
    with tempfile.TemporaryDirectory(prefix="ses_join_",dir=target) as tmp:
        dest=Path(tmp)
        def run(*cmd):
            report["commands"].append(shlex.join(cmd).replace(laser,"$LASER"))
            p=subprocess.run(cmd,cwd=dest,text=True,capture_output=True,env={**os.environ,"TMPDIR":tmp})
            if p.returncode:
                raise RuntimeError(report["commands"][-1]+"\n"+(p.stdout+p.stderr).replace(tmp,"$BUILD")[-4000:])
            return p.stdout
        try:
            shutil.copyfile("checks/oracle/wasm.js",dest/"wasm.js")
            report["shared"]=exercise(run,dest,laser)
            print("Cross-module record round trips",report["shared"]["tested"],flush=True)
            assemble(groups,dest,report)
            for arch in ("native64","wasm32"):
                v=json.loads(run(laser,"verify","session.lsrk","--lean","--target="+arch,"--json"))
                assert v["ok"] and v["lean_certify_ok"]
                report[arch]=dict(approved=v["lean_approved_sites"],residual=v["lean_total_sites"]-v["lean_approved_sites"])
            run(laser,"build","session.lsrk","--lean","--release","--emit-abi",".","--static-lib","libsession.a")
            run(laser,"build","session.lsrk","--lean","--release","--target=wasm32","-o","session.wasm")
            report["artifacts"]={name:(dest/name).stat().st_size for name in ("libsession.a","session.wasm")}
            if publish is not None:
                for name in ("session.rs","libsession.a"):
                    shutil.copyfile(dest/name,publish/name)
            report["ok"]=True
            print("Joined native64 and wasm32",groups,report["artifacts"],flush=True)
        except Exception as e:
            report["error"]=str(e).replace(str(dest),"$BUILD")
            print("Join failed",report["error"],flush=True)
    Path("joined.json").write_text(json.dumps(report,indent=2)+"\n")
    return report
