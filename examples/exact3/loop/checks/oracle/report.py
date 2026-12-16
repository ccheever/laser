"""Build replay evidence and compare the two indexed test runs."""
import csv,hashlib,json,os,platform,subprocess
from pathlib import Path

def ledger(tree):
    rows=list(csv.DictReader(Path("coverage.csv").open()))
    prefix=Path("loop/src/checks")
    files=[prefix.with_suffix(".rs")]+[p.relative_to(tree) for p in (tree/prefix).glob("*.rs")]
    files.extend(prefix/"tests"/(name+".rs") for name in ["conflicts","file_cache","format"])
    assert sorted(str(f) for f in files)==sorted(r["rust_path"] for r in rows)
    for r in rows:
        assert int(r["rust_lines"])==len((tree/r["rust_path"]).read_bytes().splitlines())
        assert all(Path(name).is_file() for name in r["k_paths"].split())
    return dict(files=len(rows),lines=sum(int(row["rust_lines"]) for row in rows))

def base():
    snapshot=max(p for p in Path("../../base/snapshot").iterdir() if p.is_dir())
    result={}
    for path in Path("vendor/base").glob("*.lsrk"):
        assert path.read_bytes()==(snapshot/path.name).read_bytes(),path
        result[path.name]=snapshot.name
        print(path,snapshot.name,flush=True)
    return result

def pins(tree,run):
    pin=os.environ.get("EXACT3_PIN")
    if (tree/".git").exists():
        actual=run(["git","rev-parse","HEAD"],tree).strip()
        assert not pin or pin==actual
        pin=actual
    rustc=run(["rustc","--version"]).strip()
    channel=next(line.split('"')[1] for line in (tree/"rust-toolchain.toml").read_text().splitlines() if line.startswith("channel"))
    assert pin and rustc.startswith("rustc "+channel+" ")
    meta=json.loads(run(["cargo","metadata","--offline","--locked","--no-deps","--format-version","1"],tree))
    users=[pkg["name"] for pkg in meta["packages"] if any(dep["name"]=="exact-loop" for dep in pkg["dependencies"])]
    return dict(exact3=pin,compiler=os.environ["K_PIN"],host=platform.platform(),rustc=rustc,
                dependents=users,group="checks",base=base(),inventory=ledger(tree),passed=False)

def compare(evidence,stock,adapter,work,tree):
    def scrub(obj):
        return json.loads(json.dumps(obj).replace(str(work),"$WORK").replace(str(tree),"$RUST_TREE"))
    evidence["stock"]=scrub(stock)
    evidence["adapter"]=scrub(adapter)
    extra=sorted(set(adapter["failed"])-set(stock["failed"]))
    evidence["new_failures"]=extra
    evidence["passed"]=not extra
    evidence["integrated"]=False
    assert not extra,extra

def publish(evidence):
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
