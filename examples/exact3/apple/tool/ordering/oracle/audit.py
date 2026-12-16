from pathlib import Path
import csv,hashlib,os,json
from replay import work,run,laser,cases,production,complete

def base():
    snapshots=Path(os.environ.get("AT_BASE_SNAPSHOTS","../../../base/snapshot"))
    result={}
    for p in sorted(Path("vendor/base").glob("*.lsrk")):
        versions=[v for v in sorted(snapshots.glob("[0-9]*")) if v.is_dir()]
        matches=[v.name for v in versions if (v/p.name).exists() and (v/p.name).read_bytes()==p.read_bytes()]
        if not matches or matches[-1]!=versions[-1].name: raise ValueError(f"{p} matches {matches}")
        result[p.name]=matches
        print(p,matches)
    return result

def debug():
    run("rustc","-O","--edition=2021",Path("oracle/debug.rs").resolve(),"-o","debug_table")
    raw=run("./debug_table")
    data=bytearray()
    for line in raw.splitlines():
        point,mask=map(int,line.split())
        assert mask in (0,3)
        data.extend(point.to_bytes(3,"little"))
    expected='b"'+''.join('\\x%02x'%b for b in data)+'"'
    assert Path("escape.lsrk").read_text().split("=")[1].strip()==expected
    return len(data)//3

def header():
    body=cases()
    exact='live=line.len==10 and line.eq_at(2,b"Symbols:")'
    assert body.count(exact)==1
    (work/"m11.lsrk").write_text(body.replace(exact,exact.replace("==",">=")))
    try:
        run(laser,"test","m11.lsrk","--json","--pilot-fuel","50000000",log="m11.log")
    except RuntimeError:
        result=json.loads((work/"m11.log").read_text())
        complete(result,"m11")
        failed=sorted(row["test"] for row in result["failures"])
        assert {"test_map_14","test_map_15","test_map_19"}<=set(failed)
        assert result["fuel_exhausted"]==0
        return failed
    raise ValueError("accepted the header length mutation")

def digest(unit):
    import fixture
    # Only map cases changed in the harvested vectors. Keep the historical
    # sweeps for unchanged units tied to their own tests and vectors.
    if unit.startswith("oracle/"):
        text=fixture.assemble(work)[len(production()):]
    elif unit in ("parse","args","escape"):
        vectors=Path("oracle/vectors.lsrk").read_text().split("pub fn test_frame_0",1)[1]
        text="".join(Path("oracle/"+p+".lsrk").read_text() for p in ("private","frames"))+vectors
    else:
        text=cases()[len(production()):]
    return hashlib.sha256(Path(unit+".lsrk").read_bytes()+text.encode()).hexdigest()

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))

def record(unit,path):
    rows=read(path)
    assert len(rows)==(24 if unit=="map" else 12)
    assert all(r["file"]==unit+".lsrk" and r["result"] in ("refused","SURVIVED") for r in rows)
    refused=sum(r["result"]=="refused" for r in rows)
    return dict(attempted=len(rows),refused=refused,equivalent=len(rows)-refused,
                compiler_pin=os.environ["K_PIN"],sha256=digest(unit),
                survivors=[(r["line"],r["was"],r["became"]) for r in rows if r["result"]=="SURVIVED"])

def survey():
    saved=json.loads(Path("oracle/sweeps.json").read_text())
    units=[Path(p).stem for p in Path("order").read_text().splitlines() if not p.startswith("vendor/")]
    launch=["oracle/"+name for name in ("manifest","options","hooks")]
    assert set(saved)==set(units+launch)
    allowed={(r["file"],r["line"],r["was"],r["became"]) for r in read(Path("mutation-survivors.tsv")) if r["reason"]}
    seen=set()
    for unit,row in saved.items():
        if row["sha256"]!=digest(unit): raise ValueError("refresh mutation sweep for "+unit)
        assert row["refused"]+len(row["survivors"])==row["attempted"]
        for line,was,became in row["survivors"]:
            assert was in Path(unit+".lsrk").read_text().splitlines()[int(line)-1]
            seen.add((unit+".lsrk",line,was,became))
    assert seen==allowed
    return {u:saved[u] for u in units},{u+".lsrk":saved[u] for u in launch}
