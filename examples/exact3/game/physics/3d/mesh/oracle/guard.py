"""Retest the surviving contract edit with the public Wasm entry enabled."""
from pathlib import Path
import hashlib
import subprocess
import sys

sys.path.insert(0,"oracle")
from check import build,laser,run,wasm_linker
import transport

script=Path("mesh/oracle/guard.mjs").resolve()


def followup(path):
    wasm_linker()
    code=transport.module(path)
    header="fn p3_mesh_resident("
    assert code.count(header)==1
    code=code.replace(header,"@export_abi\n"+header)
    needle="requires view.length>0"
    before,entry=code.split(header)
    assert entry.count(needle)==1
    for label,src in [("valid",code),("mutant",before+header+entry.replace(needle,"requires view.length>=0"))]:
        (build/"contract.lsrk").write_text(src)
        run(laser,"build","contract.lsrk","--dev","--lean","--target=wasm32","-o","contract.wasm")
        p=subprocess.run(["node",script,"contract.wasm"],cwd=build,capture_output=True,text=True,timeout=120)
        if label=="valid":
            assert p.returncode==0,p.stderr
        else:
            assert p.returncode==1 and "zero length must fail the contract" in p.stderr,p.stderr
    return dict(driver=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),stage="resident ABI",script=hashlib.sha256(script.read_bytes()).hexdigest(),
                source=hashlib.sha256(code.encode()).hexdigest())


if __name__=="__main__":
    import json
    result=json.loads(Path("mesh/sweep.json").read_text())["files"][str(transport.production)]
    for row in result["results"]:
        if "followup" in row:
            saved=row["followup"]
            assert saved["driver"]==hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
            assert saved["script"]==hashlib.sha256(script.read_bytes()).hexdigest()
    subprocess.run(["node",script,build/"contacts.wasm"],check=True)
