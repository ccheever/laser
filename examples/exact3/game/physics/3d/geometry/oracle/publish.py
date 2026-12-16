"""Keep raw assertion blocks in integration.json and link them to the run."""
import hashlib,json,sys
from pathlib import Path

group=Path("geometry")
def read(name):
    return json.loads((group/name).read_bytes())
def write(name,data):
    (group/name).write_text(json.dumps(data,indent=2)+"\n")
def digest(name):
    return hashlib.sha256((group/name).read_bytes()).hexdigest()

def integration_proof(expected):
    sys.path.insert(0,"oracle")
    from check import build,run,laser,evidence
    source=hashlib.sha256((build/"geometry.lsrk").read_bytes()).hexdigest()
    assert source==expected
    proof=dict(sha256=source)
    for arch in ("native64","wasm32"):
        result=json.loads(run(laser,"verify","geometry.lsrk","--target="+arch,"--lean","--json"))
        assert result["ok"] and result["lean_certify_ok"]
        count=result["lean_approved_sites"]
        proof[arch]=dict(approved=count,residual=result["lean_total_sites"]-count)
        print("Integrated verification",arch,proof[arch],flush=True)
    proof["commands"]=evidence["commands"]
    return proof

def publish(integrated):
    report=read("evidence.json")
    # The narrow replay resolves the vector symlink before its command
    # logger substitutes $CRATE. Store the same portable path everywhere.
    def relative(data):
        for command in data["commands"]:
            command["command"]=command["command"].replace(str(group.resolve())+"/","$CRATE/geometry/")
    relative(report)
    exchange=read("exchange.json")
    relative(exchange)
    write("exchange.json",exchange)
    verification={k:report[k] for k in ("exact3","compiler","rustc","host","vectors","sha256",
                  "vectors_sha256","wasm_vectors","three_arm_tests","native64","wasm32")}
    commands=report["commands"]
    end=next(i for i,c in enumerate(commands) if c["command"].startswith("$LASER verify geometry.lsrk --target=wasm32"))
    verification.update(mode="verify",commands=commands[:end+1])
    write("verification.json",verification)
    for key in ["exchange","packet","accepted","visits"]+(["integration","query-controls"] if integrated else []):
        path=key+".json"
        data=read(path)
        assert all(data[k]==report[k] for k in ("exact3","compiler","rustc","host"))
        if key=="integration":
            assert data["matches_stock"]
            report["integrated_verification"]=integration_proof(data["source"])
            report["laser_version"]=data["laser_version"]
            for section in ("results","stock"):
                for target in data[section].values():
                    target["failures"]=[name for name,_ in target["failures"]]
            for field in ("tests","adapter"): data.pop(field)
        else:
            assert data.get("wasm_vectors",report["wasm_vectors"])==report["wasm_vectors"]
        data["file_sha256"]=digest(path)
        report[key]=data
    bank=read("retained.json")
    assert all(bank[k]==report[k] for k in ("exact3","compiler","rustc","host"))
    assert bank["files"]==report["retained"]["files"]
    report["bank_tests"]=bank
    report["retained_sweep_sha256"]=digest("retained-sweep.json")
    if (group/"sweep.json").exists():
        report["sweep_sha256"]=digest("sweep.json")
    write("evidence.json",report)

if __name__=="__main__": publish(sys.argv[1]=="integrated")
