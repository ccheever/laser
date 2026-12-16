"""Identify each independent mutation experiment by its actual compiler inputs."""
from pathlib import Path
import hashlib
import json
import os

from flow import flow,undo
from messages import messages
from mutate import rows,verify
from render import lookup
from vectors import vectors


def suites():
    private=Path("oracle/private.lsrk").read_text()
    cut=private.index("pub fn test_ses_host_splice_edges")
    images="".join("pub fn "+part for part in vectors().split("pub fn ")
                   if part.startswith("test_ses_host_image_"))
    assert images
    return {"parts":Path("oracle/parts.lsrk").read_text(),"lookup":lookup(),"undo":undo(),"style":flow(),
            "messages":messages()+private[:cut],"splice":images+private[cut:]}


def inputs(name,tests):
    result={name+".lsrk":Path(name+".lsrk").read_bytes(),"tests":("\n"+tests).encode()}
    if name!="undo":
        result["wasm.js"]=Path("oracle/mutation_wasm.js").read_bytes()
    if name=="splice":
        result["editing.lsrk"]=('from "text.lsrk" import base_validate, base_whitespace, base_scalar\n'
                                +Path("../editing/lines.lsrk").read_text()).encode()
    else:
        result["types.lsrk"]=Path("../types.lsrk").read_bytes()
        paint=Path("../jobs/paint_requests.lsrk").read_text()
        result["jobs.lsrk"]=paint[paint.index("@export_abi"):paint.index("fn ses_jobs_copy")].encode()
    for path in Path("vendor/base").glob("*.lsrk"):
        result[path.name]=path.read_bytes()
    return result


def manifest(check_workspace=False):
    pin=os.environ["K_PIN"]
    vendor={str(p):p.read_bytes() for p in Path("vendor").rglob("*") if p.is_file()}
    result={}
    for name,tests in suites().items():
        files=inputs(name,tests)
        out=Path("oracle",name+".tsv")
        if check_workspace:
            target=Path(os.environ["CARGO_TARGET_DIR"])
            root=target/("sweep_"+name)
            for key,data in files.items():
                if key in ("number.lsrk","fields.lsrk","digest.lsrk") and not (root/key).exists():
                    continue  # Older isolated sweeps copied only imported providers.
                assert (root/key).read_bytes()==data,(name,key)
            assert (target/out.name).read_bytes()==out.read_bytes(),name
        files.update(vendor)
        for path in (Path("oracle/lookup.txt"),Path("oracle/undo.json"),Path("oracle/style.json"),out):
            files[str(path)]=path.read_bytes()
        hashes={key:hashlib.sha256(data).hexdigest() for key,data in files.items()}
        digest=hashlib.sha256(json.dumps([pin,hashes],sort_keys=True).encode()).hexdigest()
        measurements=rows(out)
        survived=sum(row["result"]=="SURVIVED" for row in measurements)
        verify(name,out,int(bool(survived)))
        result[name]=dict(compiler=pin,sha256=digest,seeded=len(measurements),
                          refused=len(measurements)-survived,survived=survived)
    return result


def cached():
    expected=json.loads(Path("oracle/sweeps.json").read_text())
    current=manifest()
    assert set(current)==set(expected)
    for name,row in current.items():
        assert row==expected[name],("stale mutation evidence",name,row)
    return current


if __name__=="__main__":
    Path("oracle/sweeps.json").write_text(json.dumps(manifest(True),indent=2)+"\n")
