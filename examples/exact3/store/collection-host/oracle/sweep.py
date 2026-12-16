"""Check sweep provenance offline. Re-sample only requested, changed inputs."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

CACHE=Path("mutation-inputs.json")
SAMPLE=Path("mutation-sample.tsv")
PIN=os.environ.get("K_PIN") or os.environ["LASER_PIN"]


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def digest(paths, pin, root=Path(".")):
    h=hashlib.sha256(pin.encode())
    for name in sorted(set(map(str,paths))):
        h.update(b"\0"+name.encode()+b"\0")
        h.update(hashlib.sha256((root/name).read_bytes()).digest())
    return h.hexdigest()


def inputs(unit):
    paths=list(Path("vendor").rglob("*.*"))
    paths.extend(Path("oracle")/name for name in
                 "fast.py mutation.py publication.py audit.py native.py portable.py queue.py prices.py".split())
    if unit=="price":
        paths.extend(["price.lsrk","oracle/price.txt"])
    elif unit=="queue":
        paths.extend(["types.lsrk","price.lsrk","packed.lsrk","queue.lsrk","session.lsrk",
                      "oracle/packed.mjs","oracle/abi.mjs","oracle/packed.lsrk","oracle/traces.json"])
    elif unit=="source":
        paths.extend(Path("oracle/order").read_text().split())
        paths.extend(Path("oracle")/name for name in
                     "order packets.jsonl direct.jsonl pages.jsonl source-guards.lsrk directives.lsrk".split())
    else:
        raise ValueError(f"{unit} needs a fixed-vector fast stage before re-sampling")
    return digest(paths,PIN)


def summarize(path,log,faults):
    allowed=rows(Path("mutation-survivors.tsv"))
    reasons={(r["file"],r["line"],r["was"],r["became"]):r["reason"] for r in allowed}
    if "unchanged copy passed" not in log or f"{len(faults)} seeded," not in log:
        raise RuntimeError(log[-800:])
    refused=0
    for r in faults:
        if r["result"]=="refused":
            refused+=1
            continue
        key=(r["file"],r["line"],r["was"],r["became"])
        if r["result"]!="SURVIVED" or not reasons.get(key):
            raise ValueError(r)
    return dict(file=path.name,seeded=len(faults),refused=refused,equivalent=len(faults)-refused)


def record(data):
    with SAMPLE.open("w") as out:
        print("file\tseeded\trefused\tequivalent",file=out)
        for file,row in sorted(data.items()):
            s=row["sample"]
            print(file,s["seeded"],s["refused"],s["equivalent"],sep="\t",file=out)
    CACHE.write_text(json.dumps(data,sort_keys=True,indent=2)+"\n")


def current(path,sample):
    return dict(compiler=PIN,inputs=inputs(path.stem),sample=sample,
                implementation=digest([path],PIN),seed=1,limit=40)


def verify(data):
    table=rows(SAMPLE)
    assert set(data)=={p.name for p in Path(".").glob("*.lsrk")}=={r["file"] for r in table}
    active=[]
    for row in table:
        path=Path(row["file"])
        info=data[path.name]
        assert all(str(info["sample"][k])==v for k,v in row.items())
        assert int(row["seeded"])==int(row["refused"])+int(row["equivalent"])
        assert digest([path],info["compiler"])==info["implementation"],path
        if "archive" in info:
            # Historical counts belong only to the named tree and compiler.
            # They are not reused as results for this build.
            continue
        if info!=current(path,info["sample"]):
            raise ValueError(f"stale survey inputs for {path}")
        active.append(path.stem)
    print("verified current sweep inputs",sorted(active),"historical only",len(data)-len(active),flush=True)


def sweep(data,units):
    directory=Path(os.environ["TMPDIR"])/"collection-mutations"
    directory.mkdir(exist_ok=True)
    for unit in units:
        path=Path(unit+".lsrk")
        prior=data.get(path.name,{})
        if prior.get("compiler")==PIN and prior.get("inputs")==inputs(unit):
            print("unchanged",path,flush=True)
            continue
        prefix='. "$CH_RUN_ENV" && ' if os.environ.get("CH_RUN_ENV") else ""
        out=directory/(unit+".tsv")
        log=out.with_suffix(".log")
        out.unlink(missing_ok=True)
        with log.open("w") as stream:
            result=subprocess.run(["kmutate",path,"--root",".","--max","40","--seed","1",
                                   "--jobs","2","--timeout","240","--out",out,
                                   "--fast",prefix+"python3 -B oracle/fast.py "+unit,
                                   "--run",prefix+"python3 -B oracle/mutation.py "+unit],
                                  stdout=stream,stderr=subprocess.STDOUT)
        if not out.exists() or result.returncode not in (0,1):
            sys.exit(log.read_text()[-800:])
        sample=summarize(path,log.read_text(),rows(out))
        print(sample,flush=True)
        data[path.name]=current(path,sample)
        record(data)


if __name__=="__main__":
    data=json.loads(CACHE.read_text())
    if sys.argv[1:2]==["sweep"]:
        sweep(data,sys.argv[2:] or [Path(k).stem for k,v in data.items() if "archive" not in v])
    verify(data)
