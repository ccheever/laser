"""Validate the lead's frozen dependencies and the effective per-file tests."""
import gzip
import hashlib
import json
from pathlib import Path
from fault import cases, suites, subset
from sweep import audit


def digest(b):
    return hashlib.sha256(b).hexdigest()


def dependencies():
    return {str(p):digest(p.read_bytes()) for p in sorted(Path("../vendor").rglob("*.lsrk"))}


def program(read=Path.read_text):
    prefix=["../vendor/api/"+f for f in ("utf8","bytes","api","batch")]
    prefix+=["../vendor/files/utf8","../vendor/files/files","../types"]
    files="crc eight format header manifest layout slot heads work".split()
    return "\n".join(read(Path(p+".lsrk")) for p in prefix+files)


def key(name, compiler, vendor, vectors, previous_launcher=None):
    read=Path.read_text
    tests=cases(vectors,suites[name].split()+["edges_"+name])
    assert tests
    # The subsetter includes the next function's leading comment. Exclude
    # comment lines from the dependency closure, retain each file verbatim.
    closure="\n".join(line for line in subset(program(read),tests).splitlines()
                       if not line.lstrip().startswith("//"))
    drivers={p:digest(read(Path(p)).encode()) for p in
             ("oracle/fault.py","oracle/sweep.sh","../oracle/wasm.js")}
    if previous_launcher:
        # Keep the original key for unchanged suites surveyed before --fast.
        # The K closure, vectors, runner and Wasm oracle still have to match.
        drivers["oracle/sweep.sh"]=previous_launcher
    else:
        drivers["oracle/full_replay.py"]=digest(Path("oracle/full_replay.py").read_bytes())
    material=dict(pin=compiler,vendor=vendor,types=digest(Path("../types.lsrk").read_bytes()),
                  source=digest(read(Path(name+".lsrk")).encode()),vectors=digest(tests.encode()),
                  closure=digest(closure.encode()),drivers=drivers)
    return digest(json.dumps(material,sort_keys=True).encode())


def check(compiler):
    data=json.loads(Path("oracle/sweep-pins.json").read_text())
    vendor=dependencies()
    assert data["vendor"]==vendor,"dependency content changed, check the lead's frozen vendor tree"
    print("Vendor files matched",data["revision"],len(vendor),flush=True)
    vectors=gzip.decompress(Path("oracle/vectors.gz").read_bytes()).decode()
    assert set(suites)==set(data["files"])
    result={}
    for name in sorted(suites):
        row=data["files"][name]
        report=Path("oracle/sweep",name+".tsv")
        assert row["key"]==key(name,row["pin"],vendor,vectors,row.get("previous_launcher")),name+" needs a new sweep"
        assert digest(report.read_bytes())==row["report"],report
        n= audit(report)
        result[name]=dict(**row,refused=n,compiler_matches=row["pin"]==compiler)
    return dict(vendor_revision=data["revision"],vendor=vendor,sweeps=result)
