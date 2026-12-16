"""Keep the lead's group runner and extend it with the readings checks."""
import json
import csv, os, re, platform, hashlib
from pathlib import Path
import sys

sys.path.insert(0, str(Path("../oracle").resolve()))
import group

if sys.version_info < (3, 10):
    def paired(a, b, *, strict=False):
        if strict and len(a) != len(b):
            raise ValueError("unequal numbers of call names and vectors")
        return zip(a, b)
    group.zip = paired

import judge
import flow
import join
import generated
import rows as shared_rows

def base_files():
    snapshots = Path(os.environ.get("EXACT3_BASE_SNAPSHOTS","../../../base/snapshot"))
    files = sorted(Path("vendor/measurements/vendor/base").glob("*.lsrk"))
    assert files
    hashes = {f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in files}
    if snapshots.is_dir():
        newest = max(d for d in snapshots.iterdir() if d.name.isdigit())
        for f in files:
            assert f.read_bytes()==(newest/f.name).read_bytes(), f
        label = newest.name
    else:
        # combined.py stages only vulkan/. Authenticate that copy against
        # the manifest recorded by a full checkout of the same revision.
        staged = Path(os.environ["CARGO_TARGET_DIR"])/"vulkan_join/checkout"
        assert staged.resolve() in Path.cwd().parents, snapshots
        assert hashes==old["base"]["sha256"]
        label = old["base"]["snapshot"]
    for f in files:
        print(f,"matches snapshot",label,flush=True)
    return dict(snapshot=label,sha256=hashes)

assert group.mode in ("check","test")
old = json.loads(Path("evidence.json").read_text())
compiler = re.search(r"git=([0-9a-f]+)", group.run([group.laser,"--version"],"compiler"))[1]
assert compiler==os.environ["K_PIN"]
data = dict(compiler=compiler,exact3=os.environ["EXACT3_PIN"],
            host=platform.system()+" "+platform.machine(),
            rustc=group.run(["rustc","--version"],"rustc").strip(),base=base_files())
data["lean"], entries = group.build()
data["native"] = group.native(entries)
data["replay"] = group.replay(entries)
if group.mode!="test":
    data["mutations"] = group.mutate()
data["joined"] = join.build()
data["generated"] = generated.check()
data["cache"] = flow.cache(old.get("cache",{}))
data["launch"] = flow.launches(old.get("launch",{}))
data["frames"] = flow.frames(old.get("frames",{}))
data["attempt"] = flow.attempts(old.get("attempt",{}))
data["shared"] = shared_rows.check()
data["admission"] = judge.check()
data["commands"] = group.commands
with Path("coverage.csv").open() as f:
    rows = list(csv.DictReader(f))
with Path("../GROUPS.tsv").open() as f:
    paths = next(r["paths"] for r in csv.DictReader(f,delimiter="\t") if r["group"]=="readings").split(",")
assert sorted(paths)==sorted(r["rust_path"] for r in rows)
for ledger in Path("..").glob("*/coverage.csv"):
    if ledger.resolve()!=Path("coverage.csv").resolve():
        with ledger.open() as f:
            assert not set(paths).intersection(r["rust_path"] for r in csv.DictReader(f)), ledger
for row in rows:
    assert row["kind"]!="test" or row["status"]!="complete"
    assert (group.rust/row["rust_path"]).read_bytes().count(b"\n")==int(row["rust_lines"])
    assert all(Path(p).is_file() for p in row["k_paths"].split())
data["coverage"] = {}
for rung in range(4):
    lengths = [int(r["rust_lines"]) for r in rows if int(r["rung"])==rung]
    data["coverage"][rung] = dict(files=len(lengths),lines=sum(lengths))
data["bypasses"] = dict(
    entries=len(entries)+sum(data[k]["controls"]["entries"] for k in ("cache","admission","shared")),
    refused=len(data["native"]["bypasses_refused"])+sum(data[k]["controls"]["refused"] for k in ("cache","admission","shared")))
assert data["bypasses"]["entries"]==data["bypasses"]["refused"]
if group.mode!="test":
    (group.S/"evidence.json").write_text(json.dumps(data,indent=2)+"\n")
