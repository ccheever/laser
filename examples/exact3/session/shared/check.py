"""Exercise the actual cross-file imports from a separate K consumer."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
sys.path.append(str(Path(__file__).resolve().parents[1]/"oracle"))
from replay_result import complete


def base_files(root):
    # The outcome reader is the first shared provider that needs JSON.
    return sorted((root.parent/"cli/vendor/base").glob("*.lsrk"))


def providers(root):
    for f in sorted(root.glob("*.lsrk")):
        yield f,re.findall(r"^pub (?:record|fn) (\w+)",f.read_text(),re.M)


def imports(root,body,only=None):
    # A consumer imports each type from its defining file, even when
    # a sibling's signature also mentions that type.
    names=set(re.findall(r"\b\w+\b",body))
    lines=[]
    for f,public in providers(root):
        selected=public if only in (None,f.name) else [n for n in public if n in names]
        if selected:
            lines.append(f'from "{f.name}" import {", ".join(selected)}')
    frozen=re.findall(r"^pub record (\w+)",(root.parent/"types.lsrk").read_text(),re.M)
    direct=[n for n in frozen if n in names]
    if direct:
        lines.append(f'from "types.lsrk" import {", ".join(direct)}')
    return "\n".join(lines)+"\n"


def tests(root):
    return "\n".join(f.read_text() for f in sorted((root/"tests").glob("*.lsrk")))


def run(dest,mode):
    root=Path.cwd()
    report=dict(compiler_pin=os.environ["K_PIN"],inputs={})
    for f in base_files(root):
        shutil.copyfile(f,dest/f.name)
        report["inputs"][f.name]=hashlib.sha256(f.read_bytes()).hexdigest()
    for f,_ in providers(root):
        shutil.copyfile(f,dest/f.name)
        report["inputs"][f.name]=hashlib.sha256(f.read_bytes()).hexdigest()
    frozen=root.parent/"types.lsrk"
    shutil.copyfile(frozen,dest/frozen.name)
    report["inputs"][frozen.name]=hashlib.sha256(frozen.read_bytes()).hexdigest()
    name=sys.argv[2]+".lsrk" if mode in ("one","fast") else None
    content=(root/"tests"/name).read_text() if name else tests(root)
    body=imports(root,content,name)+content
    (dest/"consumer.lsrk").write_text(body)
    def laser(*args):
        p=subprocess.run([os.environ["LASER"],*args],cwd=dest,text=True,capture_output=True,env={**os.environ,"TMPDIR":str(dest)})
        if p.returncode:
            print((p.stdout+p.stderr)[:2000])
            raise SystemExit(1)
        return p.stdout
    if mode=="fast":
        laser("build","consumer.lsrk","--release","--target=wasm32","-o","consumer.wasm")
        count=int(subprocess.check_output(["node","../checks/oracle/wasm.js",dest/"consumer.wasm"]))
        assert count==body.count("pub fn test_")>0
        return
    result=complete(json.loads(laser("test","consumer.lsrk","--json")),"consumer.lsrk")
    assert result["ok"] and not result["fuel_exhausted"]
    assert result["passed"]==body.count("pub fn test_")
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print(result["passed"],result["arms"],flush=True)
    report["refused"]=[]
    negative=[f.read_text() for f in sorted((root/"negative").glob("*.lsrk"))
              if mode!="one" or f'from "{name}"' in f.read_text()]
    if negative:
        imports_by_file={}
        bodies=[]
        for src in negative:
            for line in src.splitlines():
                line_import=re.fullmatch(r'from "([^"]+)" import (.+)',line)
                if line_import:
                    names=imports_by_file.setdefault(line_import[1],set())
                    names.update(t.strip() for t in line_import[2].split(","))
                else:
                    bodies.append(line)
        headers=[f'from "{f}" import {", ".join(sorted(names))}' for f,names in imports_by_file.items()]
        program="\n".join([*headers,*bodies,""])
        (dest/"negative.lsrk").write_text(program)
        p=subprocess.run([os.environ["LASER"],"test","negative.lsrk","--json"],cwd=dest,text=True,capture_output=True,env={**os.environ,"TMPDIR":str(dest)})
        failed=complete(json.loads(p.stdout),"negative.lsrk")
        count=program.count("pub fn test_")
        assert p.returncode==1 and failed["failed"]==len(failed["failures"])==count and failed["passed"]==0
        for refusal in failed["failures"]:
            assert "ContractViolation" in refusal["pilot"]
            for arm in ("native-o3","native-asan-ubsan"):
                assert refusal[arm].endswith(" 4 0")
            report["refused"].append(refusal["test"])
    if mode=="one":
        return
    laser("build","consumer.lsrk","--release","--lean","--emit-abi",".","--static-lib","libconsumer.a")
    shutil.copyfile("probe.rs",dest/"probe.rs")
    subprocess.run(["rustc","--edition=2021","-O","probe.rs","-Lnative=.","-lstatic=consumer","-o","probe"],cwd=dest,check=True)
    subprocess.run([dest/"probe"],check=True)
    report["row_probes"]=["ses_probe_paths","ses_probe_rank","ses_probe_index_contract"]
    if mode=="replay":
        return
    report.update(passed=result["passed"],arms=result["arms"],consumer=hashlib.sha256(body.encode()).hexdigest())
    for target in ["native64","wasm32"]:
        v=json.loads(laser("verify","consumer.lsrk","--lean","--target="+target,"--json"))
        assert v["ok"] and v["lean_certify_ok"]
        report[target]=dict(approved=v["lean_approved_sites"],residual=v["lean_total_sites"]-v["lean_approved_sites"])
    laser("build","consumer.lsrk","--lean","--release","--target=wasm32","-o","consumer.wasm")
    report["wasm"]=int(subprocess.check_output(["node","../checks/oracle/wasm.js",dest/"consumer.wasm"]))
    subprocess.run(["node","probe.js",dest/"consumer.wasm"],check=True)
    assert report["wasm"]==report["passed"]
    print(report["wasm"],"wasm32")
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")


if __name__=="__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as d:
        run(Path(d).resolve(),sys.argv[1] if len(sys.argv)>1 else "all")
