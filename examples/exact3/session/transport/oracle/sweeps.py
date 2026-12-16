"""Fingerprint the mutation copies, including the actual compiler and replay."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile

from portable import focused, stage
from render import replay


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def inputs():
    files = ["sources.order", "environment.sh", "oracle/sweep.sh", "oracle/sweeps.py",
             "oracle/portable.py", "oracle/render.py", "oracle/wasm.js", "oracle/seeds.tsv",
             "oracle/calls.jsonl", "oracle/lines.jsonl", "oracle/paths.txt", "oracle/state.lsrk"]
    files += Path("sources.order").read_text().splitlines()
    files += [str(p) for p in Path("vendor").rglob("*.lsrk")]
    hashes = {f: sha(f) for f in sorted(set(files))}
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as td:
        dest=Path(td)
        source=stage(dest)
        joined=hashlib.sha256(source.encode()).hexdigest()
        modules={p.name:sha(p) for p in sorted(dest.glob("*.lsrk"))}
    compiler=subprocess.check_output([os.environ["LASER"],"--version"],text=True).strip()
    assert "git="+os.environ["K_PIN"] in compiler
    return dict(compiler=compiler,compiler_pin=os.environ["K_PIN"],
                binary_sha256=sha(shutil.which(os.environ["LASER"])),
                platform=[platform.system(),platform.machine()],
                files_sha256=hashes,modules_sha256=modules,joined_sha256=joined,
                replay_sha256=hashlib.sha256(replay().encode()).hexdigest())


def result(name, path):
    with path.open() as stream:
        rows=list(csv.DictReader(stream,delimiter="\t"))
    src=Path(name).read_text().splitlines()
    assert 0<len(rows)<=40
    for row in rows:
        assert row["file"]==name and row["source"]==src[int(row["line"])-1].strip()
        assert row["result"] in ("refused","SURVIVED"), row
    tests=focused(replay(),Path(name).stem)
    assert tests.count("pub fn test_")>0
    return dict(implementation_sha256=sha(name),results="oracle/"+path.name,
                results_sha256=sha(path),focused_sha256=hashlib.sha256(tests.encode()).hexdigest(),
                focused_cases=tests.count("pub fn test_"),sampled=len(rows),
                refused=sum(row["result"]=="refused" for row in rows),
                survived=sum(row["result"]=="SURVIVED" for row in rows))


def verify():
    data=json.loads(Path("oracle/sweeps.json").read_text())
    current=inputs()
    same_host=current["platform"]==data["platform"]
    for key,value in current.items():
        # A Darwin binary cannot have the Linux binary digest. Never count
        # a foreign binary as a locally reproduced sweep.
        if not same_host and key in ("binary_sha256","platform"): continue
        if data[key]!=value: raise ValueError(f"mutation input changed: {key}")
    names={f for f in Path("sources.order").read_text().split() if not f.startswith("vendor/")}
    assert names==set(data["files"])
    reasons=Path("mutation-survivors.tsv").read_text().splitlines()[1:]
    actual=[]
    for name,item in data["files"].items():
        path=Path(item["results"])
        assert result(name,path)==item, name
        with path.open() as stream:
            for row in csv.DictReader(stream,delimiter="\t"):
                if row["result"]=="SURVIVED":
                    actual.append("\t".join((name,row["line"],row["was"]+" to "+row["became"])))
    assert sorted(actual)==sorted(row.rsplit("\t",1)[0] for row in reasons)
    return dict(manifest_sha256=sha("oracle/sweeps.json"),binary_matches=same_host,
                recorded_platform=data["platform"],binary_sha256=data["binary_sha256"])


if __name__=="__main__":
    target=Path(os.environ["CARGO_TARGET_DIR"])
    start=target/"sweep-inputs.json"
    if sys.argv[1]=="begin":
        start.write_text(json.dumps(inputs()))
    else:
        data=json.loads(start.read_text())
        assert data==inputs(), "mutation inputs changed during sweep"
        data["run"]="./oracle/sweep.sh "+" ".join(sys.argv[2:])
        data["files"]={name+".lsrk":result(name+".lsrk",target/(name+".tsv")) for name in sys.argv[2:]}
        (target/"sweeps.json").write_text(json.dumps(data,indent=2)+"\n")
