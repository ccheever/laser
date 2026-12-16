"""One-file trials with fixed Rust answers and exact input hashes."""
import csv
from collections import Counter
import tempfile
import shutil
import importlib
from stock import *
from hashlib import sha256
import replay
import compiler_guard

specs={
    "phase":("phase_check","phase.jsonl","phase frame appearance"),
    "extract":("helper_check","helpers.jsonl","extract"),
    "wakes":("helper_check","helpers.jsonl","wakes"),
    "tab":("helper_check","helpers.jsonl","tab"),
}


def stage(folder,name):
    driver,data,operations=specs[name]
    suite=importlib.import_module(driver)
    keys={"navigation_"+item for item in operations.split()}
    rows=[v for v in [*suite.vectors(),*suite.controls()] if v[0] in keys]
    assert rows
    tests="\n".join(replay.test(i,*row) for i,row in enumerate(rows))
    for file in [group/(name+".lsrk"),root/"forms/oracle/once.py",root/"oracle/native_report.py",root/"oracle/wasm.js"]:
        shutil.copyfile(file,folder/file.name)
    (folder/"order").write_text(name+".lsrk\n")
    (folder/"providers").write_text(replay.providers())
    (folder/"tests").write_text(tests)
    scripts=[here/(driver+".py"),here/data,here/"stock.py",here/"sweep.py",root/"forms/oracle/replay.py",
             root/"oracle/projections.py",root/"oracle/compiler_guard.py",root/"oracle/environment.sh"]
    return dict(**compiler_guard.identity(),vectors=len(rows),seed=1,limit=40,exact3=os.environ["EXACT3_PIN"],
                files={f.name:sha256(f.read_bytes()).hexdigest() for f in sorted(folder.iterdir())},
                drivers={str(f.relative_to(root)):sha256(f.read_bytes()).hexdigest() for f in scripts})


def validate(name,rows):
    assert 0<len(rows)<=40
    lines=(group/(name+".lsrk")).read_text().splitlines()
    seen=Counter()
    for r in rows:
        assert r["file"]==name+".lsrk" and r["result"] in ("refused","SURVIVED")
        assert r["source"].strip()==lines[int(r["line"])-1].strip()
        if r["result"]=="SURVIVED":seen[(r["line"],r["was"],r["became"])]+=1
    allowed=Counter()
    reasons=group/"mutation-survivors.tsv"
    if reasons.is_file():
        for r in csv.DictReader(reasons.open(),delimiter="\t",quoting=csv.QUOTE_NONE):
            if r["file"]==name+".lsrk" and r["reason"].strip():
                allowed[(r["line"],r["was"],r["became"])]+=1
    assert seen==allowed,(name,seen,allowed)
    return len(rows)-sum(seen.values())


def sweep(name):
    ledger=here/(name+"-sweep.json")
    trial=work/("nav-"+name+"-trial.json")
    pin=compiler_guard.identity()
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        inputs=stage(folder,name)
        for path in [ledger,trial]:
            if not path.exists():continue
            row=json.loads(path.read_text())
            if row.get("inputs")==inputs:
                results=row["rows"]
                print("Matched",path.name,len(results),flush=True)
                break
        else:
            prefix='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B once.py'
            target=work/("nav-"+name+"-mutations.tsv")
            target.unlink(missing_ok=True)
            status=subprocess.call(["kmutate",name+".lsrk","--root",".","--seed","1","--max","40","--jobs","1",
                                    "--out",str(target),"--fast",prefix+" fast","--run",prefix],cwd=folder)
            assert status in (0,1)
            compiler_guard.verify(pin)
            results=list(csv.DictReader(target.open(),delimiter="\t",quoting=csv.QUOTE_NONE))
            trial.write_text(json.dumps(dict(inputs=inputs,rows=results),indent=2)+"\n")
        compiler_guard.verify(pin)
        refused=validate(name,results)
        full=dict(inputs=inputs,rows=results,refused=refused)
        if not ledger.exists() or json.loads(ledger.read_text())!=full:
            ledger.write_text(json.dumps(full,indent=2)+"\n")


if __name__=="__main__":
    for name in sys.argv[1:] or specs:sweep(name)
