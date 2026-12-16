"""Replay one module's fixed answers, or verify its recorded kmutate inputs."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

directory = Path("oracle/sweeps")


def order(name):
    return directory / (name + ".order")


def sources(name):
    return [Path(stem + ".lsrk") for stem in order(name).read_text().splitlines()]


def manifest(name):
    result = directory / (name + ".tsv")
    files = {*sources(name), *Path("vendor").rglob("*.lsrk"),
             Path("oracle/sweep.py"), order(name), result}
    assert Path(name+".lsrk") in files and result.stat().st_size
    return dict(pin=os.environ["K_PIN"], sha256={
        str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)
    })


def recorded():
    results = {}
    for path in sorted(directory.glob("*.order")):
        actual = manifest(path.stem)
        old = json.loads(path.with_suffix(".json").read_text())
        assert old == actual, ("stale sweep", path.stem,
            [k for k,v in actual["sha256"].items() if old["sha256"].get(k)!=v])
        results[path.stem] = dict(pin=actual["pin"], trials=len(path.with_suffix(".tsv").read_text().splitlines())-1,
                                  manifest=hashlib.sha256(path.with_suffix(".json").read_bytes()).hexdigest())
    return results


def replay(name, fast):
    body = "\n".join(p.read_text() for p in sources(name))
    body = re.sub(r"^from [^\n]+\n","",body,flags=re.M)
    tests = re.findall(r"^pub fn (test_sec_\w+)\(\)",body,re.M)
    assert tests and len(set(tests)) == len(tests)
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp)/"replay.lsrk"
        if fast:
            body += "\npub fn sweep() -> u32:\n\tfacets no_gc, fuel\n"
            for i,test in enumerate(tests,1):
                body += f"\tif not {test}(): return {i}\n"
            body += "\treturn 0\n"
        src.write_text(body)
        laser=os.environ["LASER"]
        if fast:
            p=subprocess.run([laser,"run",src,"--entry","sweep"],stdout=subprocess.PIPE,text=True,check=True)
            assert p.stdout.strip()=="0",p.stdout
        else:
            p=subprocess.run([laser,"test",src,"--json"],stdout=subprocess.PIPE,text=True,check=True)
            report=json.loads(p.stdout)
            entry,=report["entries"]
            assert report["ok"] and entry["status"]=="complete" and report["passed"]==len(tests)


if __name__=="__main__":
    name, mode=sys.argv[1:]
    if mode=="record":
        order(name).with_suffix(".json").write_text(json.dumps(manifest(name),indent=2)+"\n")
    else:
        assert mode in ("fast","full")
        replay(name,mode=="fast")
