"""Fingerprint the portable replay, its generators and the sampled faults."""
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import owners

manifest=Path("oracle/sweeps/inputs.json")


def files():
    return (Path("join.list").read_text().splitlines()+["oracle/adapter/values.lsrk"]+
            ["retained/"+n+".lsrk" for n in owners.owners])


def digest(paths,base=Path(".")):
    h=hashlib.sha256()
    for path in sorted(paths):
        if path.is_file():
            h.update(path.relative_to(base).as_posix().encode()+b"\0")
            h.update(hashlib.sha256(path.read_bytes()).digest())
    return h.hexdigest()


def stamp(file):
    source=Path(file)
    name=source.stem
    root=manifest.parent
    pin=root/(name+".pin")
    if not pin.exists(): pin=root/"compiler.txt"
    inputs=[source,pin,root/(name+".tsv"),Path("oracle/vectors.txt")]
    scripts=[Path("oracle",f) for f in ("mutant.py","fast.py","wasm.js","mutate.sh")]
    if name in owners.extras():
        scripts.append(Path("oracle/owners.py"))
        with tempfile.TemporaryDirectory() as output:
            owners.stage(Path(output),name,True)
            replay=digest(Path(output).glob("*.lsrk"),Path(output))
        if name=="ledger": inputs.append(Path("oracle/probes.txt"))
    else:
        inputs.append(Path("oracle",name+"_tests.lsrk"))
        if name=="events": inputs.append(Path("drawing.lsrk"))
        if name=="values": inputs.append(Path("oracle/values.txt"))
        scripts.extend(Path("oracle",f) for f in ("check.py","deps.py","values.py","records.py","flight.py"))
        replay=digest(inputs)
    return dict(compiler=pin.read_text().strip(),inputs=digest(inputs),program=replay,
                scripts=digest(scripts),vendor=digest(Path("vendor").rglob("*")))


def verify(file):
    recorded=json.loads(manifest.read_text())[file]
    actual=stamp(file)
    assert recorded==actual,(file,"mutation inputs changed", [k for k in actual if actual[k]!=recorded.get(k)])
    return hashlib.sha256(json.dumps(actual,sort_keys=True).encode()).hexdigest()


if __name__=="__main__":
    data=json.loads(manifest.read_text()) if manifest.exists() else {}
    for file in sys.argv[1:]:
        assert file in files()
        data[file]=stamp(file)
    manifest.write_text(json.dumps(data,sort_keys=True,indent=2)+"\n")
