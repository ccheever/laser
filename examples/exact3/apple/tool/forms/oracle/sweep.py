"""Bounded per-file sweeps. A hit requires the same compiler, driver and staged bytes."""
import csv
import tempfile
import shutil
import sys
from collections import Counter
from replay import *
import journey_check
import bar_check
import field_check

cases={
    "bars":"bar_swift bar_product bar_spawn",
    "products":"product profile journey",
    "profiles":"profile journey",
    "journey":"frames journey observe device replace",
    "replace":"replace",
    "walk":"steps walk field_build keyboard plist",
}


def stage(folder,name):
    suite={"bars":bar_check,"walk":field_check}.get(name,journey_check)
    names={"forms_"+x for x in cases[name].split()}
    rows=[v for v in [*suite.vectors(),*suite.controls()] if v[0] in names]
    if name=="walk":
        rows=list({(op,tuple(args.items()),want):(op,args,want) for op,args,want in rows}.values())
    tests="\n".join(test(i,*v) for i,v in enumerate(rows))
    order=["bars.lsrk","products.lsrk","profiles.lsrk","journey.lsrk","replace.lsrk"]
    if name=="bars":order=order[:1]
    if name=="walk":order.append("walk.lsrk")
    for unit in order:shutil.copyfile(group/unit,folder/unit)
    (folder/"order").write_text("\n".join(order)+"\n")
    (folder/"providers").write_text(providers())
    (folder/"tests").write_text(tests)
    for file in [here/"once.py",root/"oracle/native_report.py",root/"oracle/wasm.js"]:
        shutil.copyfile(file,folder/file.name)
    sources=[here/"replay.py",here/"sweep.py",Path(suite.__file__),root/"oracle/projections.py",
             root/"oracle/compiler_guard.py",root/"oracle/environment.sh",
             here/{"bars":"bars.tsv","walk":"fields.jsonl"}.get(name,"journeys.jsonl")]
    return dict(**compiler_guard.identity(),vectors=len(rows),seed=1,limit=40,
                files={p.name:sha256(p.read_bytes()).hexdigest() for p in sorted(folder.iterdir())},
                driver={str(p.relative_to(root)):sha256(p.read_bytes()).hexdigest() for p in sources})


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
    pin=compiler_guard.identity()
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        inputs=stage(folder,name)
        saved=json.loads(ledger.read_text()) if ledger.is_file() else {}
        if saved.get("inputs")==inputs:
            assert saved['refused']==validate(name,saved['rows'])
            print("Validated",name,len(saved['rows']),flush=True)
            return
        prefix='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B once.py'
        target=work/(name+"-mutations.tsv")
        target.unlink(missing_ok=True)
        status=subprocess.call(["kmutate",name+".lsrk","--root",".","--seed","1","--max","40","--jobs","1",
                                "--out",str(target),"--fast",prefix+" fast","--run",prefix],cwd=folder)
        assert status in (0,1)
        compiler_guard.verify(pin)
        rows=list(csv.DictReader(target.open(),delimiter="\t",quoting=csv.QUOTE_NONE))
        raw=dict(inputs=inputs,rows=rows)
        (work/(name+"-trial.json")).write_text(json.dumps(raw,indent=2)+"\n")
        raw["refused"]=validate(name,rows)
        ledger.write_text(json.dumps(raw,indent=2)+"\n")


if __name__=="__main__":
    for name in sys.argv[1:] or cases:sweep(name)
