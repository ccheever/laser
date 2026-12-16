"""Keep historical samples distinct from today's replayable evidence."""
from pathlib import Path
from hashlib import sha256
import json, os, subprocess, re

def digest(data):
    return sha256(data).hexdigest()

def inputs(src,d,cases):
    version=subprocess.check_output([os.environ["LASER"],"--version"],text=True)
    compiler=re.search(r"\bgit=([a-f0-9]{40})\b",version)[1]
    assert compiler==os.environ["K_PIN"]
    joined={p.name:digest(p.read_bytes()) for p in sorted(d.glob("*.lsrk"))
            if p.name not in ("regions.lsrk","replay.lsrk") and not p.name.startswith("mutant")}
    files=[Path("check.sh"),*(Path("oracle")/name for name in (
        "check.py","laser_report.py","focused.py","replay.py","wasm.mjs","mutate.sh",
        "vectors.tsv","regions.json","ownership.lsrk","pages.lsrk"))]
    return dict(compiler=compiler,joined=digest(src.encode()),tests=digest("\n".join(cases).encode()),
        staged_imports=joined,files={str(p):digest(p.read_bytes()) for p in files},
        vendor={str(p):digest(p.read_bytes()) for p in sorted(Path("vendor").rglob("*.lsrk"))})

def snapshot(src,d,cases):
    current=inputs(src,d,cases)
    samples={}
    for p in sorted(Path("oracle/mutation").glob("*.tsv")):
        refreshed=p.stem in ("stream","loader_values")
        pin="3214567e" if p.stem in ("access","manifest") else "335a4d45"
        name=p.stem+".lsrk"
        samples[name]=dict(report=digest(p.read_bytes()),source=digest(Path(name).read_bytes()),
            compiler=current["compiler"] if refreshed else pin,historical=not refreshed)
    return dict(inputs=current,samples=samples)

def verify(src,d,cases):
    record=Path("oracle/mutation-inputs.json")
    actual=snapshot(src,d,cases)
    expected=json.loads(record.read_text())
    if actual!=expected:
        raise RuntimeError("Mutation inputs differ. Inspect the changed sources, dependencies or vectors before reusing reports.")
    files=["oracle/mutations.py","oracle/mutation_inputs.py","mutation-survivors.tsv","oracle/refusals.tsv"]
    return digest(record.read_bytes()+b"".join(Path(p).read_bytes() for p in files))
