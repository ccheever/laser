"""Keep independent, reproducible mutation inputs for added implementation files."""
import csv, hashlib, json, os, re, runpy, shutil, subprocess, sys
from pathlib import Path

here = Path("roles/oracle")
scratch = Path(os.environ["CARGO_TARGET_DIR"]) / "roles-faults"

def digest(data):
    return hashlib.sha256(data).hexdigest()

def stage(name):
    from focus import focus
    runner = runpy.run_path(str(here/"run.py"))
    src = (here.parent/name).read_text()
    body = runner["code"]()
    direct = re.sub('^from .* import .*$', '', src, flags=re.M)
    tests = (here/"extra"/name).read_text()
    focused = focus(body, direct, tests)
    before, after = focused.split(direct)
    work = scratch/name[:-5]
    work.mkdir(parents=True,exist_ok=True)
    (work/"before").write_text(before)
    (work/"after").write_text(after+"\n"+tests)
    shutil.copy("oracle/wasm.mjs",work)
    stamps = {str(p): digest(p.read_bytes()) for p in [
        here.parent/name, here/"extra"/name, here/"targeted.py", here/"run.py",
        here/"provider.py", here/"vectors.txt", Path("oracle/focus.py"),Path("oracle/wasm.mjs")]}
    stamps.update(before=digest(before.encode()),after=digest(after.encode()),
                  compiler=os.environ["LASER_PIN"])
    return work, stamps

def once(fast):
    work=Path(os.environ["KS_UNIT"])
    source=Path(os.environ["KS_FILE"]).read_text()
    unit=work/"before"
    Path("unit.lsrk").write_text(unit.read_text()+re.sub('^from .* import .*$', '', source, flags=re.M)+(work/"after").read_text())
    laser=os.environ["LASER"]
    if fast:
        subprocess.run([laser,"build","unit.lsrk","--target=wasm32","--lean","-o","unit.wasm","--json"],check=True)
        subprocess.run(["node",work/"wasm.mjs","unit.wasm"],check=True)
    else:
        report=json.loads(subprocess.check_output([laser,"test","unit.lsrk","--json"]))
        assert report["ok"] and report["passed"] and len(report["entries"])==1
        assert report["entries"][0]["status"]=="complete"

def check(name):
    work,stamps=stage(name)
    table=here/(name[:-5]+".tsv")
    cache=table.with_suffix(".json")
    if not cache.exists() or json.loads(cache.read_text())["inputs"]!=stamps:
        cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/targeted.py '
        args=["kmutate","roles/"+name,"--root","roles","--max","40","--jobs","2",
              "--fast",cmd+"--fast","--run",cmd+"--run","--out",str(work/"results.tsv")]
        status=subprocess.run(args,env=dict(os.environ,KS_FILE=name,KS_UNIT=str(work)))
        assert status.returncode in (0,1) and stage(name)[1]==stamps
        shutil.copy(work/"results.tsv",table)
        cache.write_text(json.dumps(dict(inputs=stamps,sha256=digest(table.read_bytes()),
                  command=args[:-1]+["$CARGO_TARGET_DIR/roles-faults/"+work.name+"/results.tsv"]),indent=2)+"\n")
    data=json.loads(cache.read_text())
    assert data["sha256"]==digest(table.read_bytes())
    rows=list(csv.DictReader(table.read_text().splitlines(),delimiter='\t'))
    assert len(rows)==40 and all(r["file"]==name and r["result"] in ("refused","SURVIVED") for r in rows)
    return rows,data

if __name__=="__main__":
    if sys.argv[1] in ("--fast","--run"):
        once(sys.argv[1]=="--fast")
    else:
        sys.path.insert(0,str(Path("oracle").resolve()))
        check(sys.argv[1])
