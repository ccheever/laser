import csv, hashlib, json, os, subprocess, sys
from pathlib import Path

folder=Path("oracle/mutations")
baseline=(folder/"base-order").read_bytes()
argument_order=(folder/"argument-order").read_bytes()
assert argument_order==baseline+b"arguments.lsrk\n"
assert Path("order").read_bytes()==argument_order+b"fragments.lsrk\n"

def identity():
    h=hashlib.sha256()
    paths=[Path(p) for p in baseline.decode().splitlines()]
    paths += [Path("order"),Path("oracle/cases.py"),Path("oracle/join.py"),Path("oracle/fast.py"),*sorted(Path("oracle").glob("*.json")),Path("oracle/wasm.js"),Path("oracle/jobs.lsrk")]
    for p in paths:
        h.update(str(p).encode()+b"\0"+(baseline if p==Path("order") else p.read_bytes()))
    h.update(os.environ["K_PIN"].encode())
    return h.hexdigest()

def sweep(refresh=False):
    sources=sorted(p for p in baseline.decode().splitlines() if "/" not in p)
    assert set(sources)|{"arguments.lsrk","fragments.lsrk"}=={p.name for p in Path(".").glob("*.lsrk")}
    results=[]
    folder.mkdir(exist_ok=True)
    start=identity()
    for src in sources:
        name=folder/(Path(src).stem+".tsv")
        if refresh:
            env=dict(os.environ,DIST_PEER=str(Path("..").resolve()))
            cmd=["kmutate",src,"--root",".","--max","40","--jobs","2","--timeout","60","--out",name.resolve(),"--fast","python3 -B oracle/fast.py","--run","python3 -B oracle/fast.py"]
            proc=subprocess.run(cmd,env=env)
            if proc.returncode not in (0,1): proc.check_returncode()
        rows=list(csv.DictReader(name.open(),delimiter="\t"))
        assert all(r["file"]==src for r in rows)
        results.extend(rows)
    if refresh:
        assert start==identity()
        (folder/"identity").write_text(start+"\n")
    assert (folder/"identity").read_text().strip()==start,"stale mutation sweep"
    survivors=[r for r in results if r["result"]!="refused"]
    return dict(sha256=start,command="kmutate FILE --root . --max 40 --jobs 2 --timeout 60 --run 'python3 -B oracle/fast.py'",
                seeded=len(results),refused=len(results)-len(survivors),survivors=survivors)

if __name__=="__main__":
    print(sweep(True))


def batch_identity():
    h=hashlib.sha256()
    files=argument_order.decode().splitlines()
    for name in files+["order","oracle/arguments.py","oracle/private.json","oracle/cases.py",
                       "oracle/join.py","oracle/wasm.js","oracle/mutations/arguments.tsv"]:
        h.update(name.encode()+b"\0"+(argument_order if name=="order" else Path(name).read_bytes()))
    h.update(os.environ["K_PIN"].encode())
    return h.hexdigest()

def batch_result():
    digest=batch_identity()
    assert digest==(folder/"arguments.sha256").read_text().strip(),"stale argument sweep"
    rows=list(csv.DictReader((folder/"arguments.tsv").open(),delimiter="\t"))
    assert len(rows)==40 and all(r["file"]=="arguments.lsrk" for r in rows)
    assert [(r["line"],r["was"],r["became"],r["result"]) for r in rows if r["result"]!="refused"]==[("42","false","true","SURVIVED")]
    return dict(sha256=digest,compiler=os.environ["K_PIN"],seeded=40,refused=39,equivalent=["arguments.lsrk:42"],
                command="kmutate arguments.lsrk --root . --max 40 --jobs 2 --timeout 60 --fast 'python3 -B oracle/arguments.py fast' --run 'python3 -B oracle/arguments.py'")

def provider_digest(stem,source,files):
    h=hashlib.sha256(source.encode())
    for name in [*files,"oracle/cases.py","oracle/wasm.js",f"oracle/mutations/{stem}.tsv"]:
        h.update(name.encode()+b"\0"+Path(name).read_bytes())
    h.update(os.environ["K_PIN"].encode())
    return h.hexdigest()

def request_digest():
    from adapter.provider import source
    return provider_digest("requests",source(),["oracle/adapter/provider.py","oracle/exls_check.py","oracle/fixtures/exls.json"])

def request_result():
    digest=request_digest()
    assert digest==(folder/"requests.sha256").read_text().strip()
    rows=list(csv.DictReader((folder/"requests.tsv").open(),delimiter="\t"))
    assert len(rows)==40 and all(r["file"]=="oracle/adapter/requests.lsrk" for r in rows)
    assert [(r["line"],r["was"],r["became"],r["result"]) for r in rows if r["result"]!="refused"]==[("12",">",">=","SURVIVED")]
    return dict(sha256=digest,compiler=os.environ["K_PIN"],seeded=40,refused=39,equivalent=["requests.lsrk:12"],
                command="kmutate oracle/adapter/requests.lsrk --root . --max 40 --jobs 2 --timeout 60 --fast 'python3 -B oracle/exls_check.py fast' --run 'python3 -B oracle/exls_check.py'")

def new_digest(stem):
    if stem=="manifest":
        from adapter.manifest import source
        files=["oracle/adapter/manifest.py","oracle/manifest_check.py","oracle/manifest_wasm.js","oracle/fixtures/manifest.json"]
        files.extend(str(p) for p in sorted(Path("vendor/contract").rglob("*.lsrk")))
        files.extend(str(p) for p in sorted(Path("vendor/base").glob("*.lsrk")))
        return provider_digest(stem,source(),files)
    from join import join
    assert stem=="fragments"
    return provider_digest(stem,join(),["order","oracle/fragments.py","oracle/join.py","oracle/private.json",*Path("order").read_text().splitlines()])

def new_result(stem):
    digest=new_digest(stem)
    assert digest==(folder/(stem+".sha256")).read_text().strip(),stem
    rows=list(csv.DictReader((folder/(stem+".tsv")).open(),delimiter="\t"))
    file,driver,count=("oracle/adapter/manifest.lsrk","manifest_check",40) if stem=="manifest" else ("fragments.lsrk","fragments",28)
    assert len(rows)==count and all(r["file"]==file for r in rows)
    left=[(r["line"],r["was"],r["became"],r["result"]) for r in rows if r["result"]!="refused"]
    assert left==([] if stem=="manifest" else [("8","<","<=","SURVIVED"),("8","0","1","SURVIVED")])
    return dict(sha256=digest,compiler=os.environ["K_PIN"],seeded=count,refused=count-len(left),equivalent=[f"{file}:{r[0]}" for r in left],
                command=f"kmutate {file} --root . --max 40 --jobs 2 --timeout 60 --fast 'python3 -B oracle/{driver}.py fast' --run 'python3 -B oracle/{driver}.py'")
