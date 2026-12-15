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


def providers(root):
    for f in sorted(root.glob("*.lsrk")):
        yield f,re.findall(r"^pub (?:record|fn) (\w+)",f.read_text(),re.M)


def imports(root):
    return "".join(f'from "{f.name}" import {", ".join(names)}\n' for f,names in providers(root))


def tests(root):
    return "\n".join(f.read_text() for f in sorted((root/"tests").glob("*.lsrk")))


def run(dest,mode):
    root=Path.cwd()
    report=dict(compiler_pin=os.environ["K_PIN"],inputs={})
    for f,_ in providers(root):
        shutil.copyfile(f,dest/f.name)
        report["inputs"][f.name]=hashlib.sha256(f.read_bytes()).hexdigest()
    if mode=="one":
        name=sys.argv[2]+".lsrk"
        provider=root/name
        names=dict(providers(root))[provider]
        body=f'from "{name}" import {", ".join(names)}\n'+(root/"tests"/name).read_text()
    else:
        body=imports(root)+tests(root)
    (dest/"consumer.lsrk").write_text(body)
    def laser(*args):
        p=subprocess.run([os.environ["LASER"],*args],cwd=dest,text=True,capture_output=True,env={**os.environ,"TMPDIR":str(dest)})
        if p.returncode:
            print((p.stdout+p.stderr)[:2000])
            raise SystemExit(1)
        return p.stdout
    result=json.loads(laser("test","consumer.lsrk","--json"))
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
        failed=json.loads(p.stdout)
        count=program.count("pub fn test_")
        assert p.returncode and failed["failed"]==len(failed["failures"])==count and failed["passed"]==0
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
