"""Refuse a zero or false return from every catalogue ABI entry, one by one."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import os, re, subprocess, tempfile
from join import join
from replay import tests

def bypass(work,evidence):
    source=join("../types.lsrk")
    suite=tests(Path("oracle/vectors.tsv").read_text())
    functions=list(re.finditer(r"^pub fn (cp_\w+)\(.*?\) -> (\w+):\n((?:\t[^\n]*\n)+)",source,re.M))
    assert len(functions)==source.count("pub fn cp_") and functions
    runner=Path("oracle/wasm.js").resolve()

    def attempt(item):
        name=item[1]
        default="false" if item[2]=="bool" else "0"
        mutant=source[:item.start(3)]+"\treturn "+default+"\n"+source[item.end(3):]+suite
        return reject(name,mutant)

    def reject(name,mutant):
        with tempfile.TemporaryDirectory(dir=work) as folder:
            Path(folder,"bypass.lsrk").write_text(mutant)
            build=subprocess.run([os.environ["LASER"],"build","bypass.lsrk","--release","--lean","--target=wasm32","-o","bypass.wasm"],cwd=folder,capture_output=True,text=True)
            if build.returncode:
                raise RuntimeError(name+" failed to compile: "+(build.stdout+build.stderr)[-400:])
            test=subprocess.run(["node",runner,"bypass.wasm",str(suite.count("pub fn test_"))],cwd=folder,capture_output=True,text=True)
            failed=re.search(r"test_cp_catalogue_\w+ \d+ \d+",test.stderr)
            if test.returncode!=1 or not failed:
                raise RuntimeError("no replay rejection of "+name+" "+test.stderr[:200])
            return (name,failed[0])

    def audit(fault):
        name,before,after=fault
        assert source.count(before)==1
        return reject(name,source.replace(before,after)+suite)

    with ThreadPoolExecutor(max_workers=2) as pool:
        audited=dict(pool.map(audit,[
            ("m16","c==10 or c==12 or c==13","c==10 or c==13"),
            ("m17","valued==0 and cp_catalogue_is","cp_catalogue_is"),
        ]))
        evidence["rungs"]["2"].append(dict(command="oracle/bypass.py (audit m16, m17)",seeded=len(audited),refused=audited,exit=0))
        print("Audited faults refused",audited,flush=True)
        refused=dict(pool.map(attempt,functions))
    evidence["rungs"]["2"].append(dict(command="oracle/bypass.py ($LASER build --release --lean --target=wasm32, node oracle/wasm.js)",seeded=len(functions),refused=refused,exit=0))
    print("Entry bypasses refused",len(refused),flush=True)
    return len(refused)
