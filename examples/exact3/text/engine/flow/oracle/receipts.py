"""Bind prior fault results to the actual programs and recorded inputs."""
from hashlib import sha256
import json
import os
from pathlib import Path
from sweep import units

flow = Path(__file__).resolve().parents[1]
oracle = flow / "oracle"
engine = flow.parent
scratch = Path(os.environ["TMPDIR"])
samples = oracle / "sweeps"


def digest(p):
    return sha256(p.read_bytes()).hexdigest()


def common(pin):
    return dict(pin=pin, vendor={str(p.relative_to(engine)):digest(p)
                for p in sorted((engine/"vendor").rglob("*")) if p.is_file()})


def vendor_check():
    snapshots = engine.parents[1] / "base/snapshot"
    if not snapshots.exists() and os.getenv("LANE_ROOT"):
        snapshots = Path(os.environ["LANE_ROOT"]) / "laser/examples/exact3/base/snapshot"
    latest = max((p for p in snapshots.iterdir() if p.name.isdecimal()), key=lambda p:int(p.name))
    base = engine / "vendor/base"
    checked = {}
    for p in sorted(base.glob("*/*")):
        for file in (sorted(p.rglob("*")) if p.is_dir() else [p]):
            if file.is_file():
                key = str(file.relative_to(base).as_posix().split("/",1)[1])
                if (latest/key).read_bytes()!=file.read_bytes():
                    raise RuntimeError(f"Re-vendor {key} from base snapshot {latest.name}")
                checked[key] = digest(file)
    assert "text.lsrk" in checked
    print("Matching base snapshot",latest.name,*checked,flush=True)
    return dict(snapshot=latest.name, files=checked)


def sample(name, fast=False):
    unit = units[name]
    inputs = [flow/(name+".lsrk"), oracle/"sweep.py"]
    if name in ("items","access"):
        inputs += [oracle/"access_bounds.lsrk"]
    if name in ("paragraph","publish","views"):
        inputs += [oracle/"boundaries.lsrk"]
    if name=="owner":
        inputs += [oracle/"owner.rs", oracle/"pages.rs", oracle/"seal.lsrk"]
    if name=="item_owner":
        inputs += [oracle/"store.rs"]
    if name=="owner":
        inputs += [scratch/"paragraph.bin",scratch/"views.bin"]
    if fast:
        inputs += [oracle/"sample.py"]
        if name=="paragraph":
            inputs += [scratch/"audit_tests.lsrk",oracle/"audit_vectors.lsrk",oracle/"paragraph_bounds.lsrk"]
    return dict(joined=digest(scratch/(unit+".lsrk")), fast=fast,
                inputs={(p.name if p.parent==scratch else str(p.relative_to(flow))):digest(p) for p in inputs},
                report=digest(samples/("sweep-"+name+".tsv")))


def verify_samples(env):
    path = samples / "inputs.json"
    data = json.loads(path.read_text())
    if env != data["environment"]:
        raise RuntimeError("Sweep compiler or vendor changed")
    for name in units:
        expected = data["samples"][name]
        if expected != sample(name, expected["fast"]):
            raise RuntimeError(f"Changed mutation inputs for {name}. Run ./check.sh sweep {name}")
    return digest(path)


class Directed:
    def __init__(self, env):
        self.path = samples / "directed.json"
        self.base = dict(environment=env, scripts={str(p.relative_to(engine)):digest(p) for p in
            [engine/"oracle/test_report.py",engine/"oracle/run.py",oracle/"check.py",oracle/"receipts.py"]})
        old = json.loads(self.path.read_text()) if self.path.exists() else {}
        self.prior = old.get("tests",{}) if old.get("base")==self.base and not os.getenv("FLOW_FRESH_DIRECTED") else {}
        self.fresh = {}
        self.reused = []

    def lookup(self, name, source):
        key = sha256(source.encode()).hexdigest()
        self.fresh[name] = dict(joined=key)
        prior = self.prior.get(name,{})
        if prior.get("joined")==key and prior["failed"]>0:
            self.reused.append(name)
            self.fresh[name] = prior
            return prior["failed"]

    def save(self, counts):
        assert counts.keys()==self.fresh.keys()
        for name,n in counts.items():
            assert n>0
            self.fresh[name]["failed"]=n
        self.path.write_text(json.dumps(dict(base=self.base,tests=self.fresh),indent=2)+"\n")
        return dict(receipt=digest(self.path),reused=self.reused)
