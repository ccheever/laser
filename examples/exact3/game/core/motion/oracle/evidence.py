import json, os, platform, re, hashlib
from pathlib import Path
here = Path(os.environ["here"])
def verify(target):
    v=json.loads(Path(target+".json").read_text())
    assert v["ok"] and v["lean_certify_ok"] and v["verification_mode"]=="lean4"
    a,n=v["lean_approved_sites"], v["lean_total_sites"]
    return dict(approved=a,total=n,residual=n-a)
def tests(name):
    data=Path(name+".log").read_text()
    pairs=re.findall(r'3-arm parity test [^:]+: (\d+)/(\d+) passed',data)
    assert pairs and all(a==b for a,b in pairs)
    return sum(int(a) for a,b in pairs)
counts=json.loads(Path("counts.json").read_text())
mutants=int(re.search(r'rejected (\d+) mutations',Path("mutations.log").read_text())[1])
assert str(counts["sample"]) in Path("wasm.log").read_text()
evidence=dict(compiler_pin=os.environ["compiler_pin"],exact3_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    host=platform.platform(),entry="./check.sh",library_sha256=hashlib.sha256(Path("motion.lsrk").read_bytes()).hexdigest(),
    rungs={"1":dict(commands=["laser verify motion.lsrk --lean --json --target={native64,wasm32}",
        "laser build motion.lsrk --lean --release --emit-abi abi --static-lib libmotion.a",
        "laser build motion.lsrk --lean --release --target=wasm32 -o motion.wasm"],
        native64=verify("native64"),wasm32=verify("wasm32")),
    "2":dict(commands=["cargo build --offline --locked -p exact-game-core","rustc oracle/record.rs (see check.sh)","./record",
        "python3 oracle/replay.py (laser test tests.lsrk)","node oracle/wasm.mjs","python3 oracle/mutate.py"],
        vectors=counts,tests=tests("replay"),wasm_samples=counts["sample"],mutations_refused=mutants)})
(here/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
