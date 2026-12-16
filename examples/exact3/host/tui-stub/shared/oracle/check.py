"""Cross-module proof jobs. Each mutation gets its own project copy."""
import csv, json, os, platform, shutil, subprocess, sys
from pathlib import Path
sys.path.insert(0, str(Path("oracle").resolve()))
from laser_test import report as test_report

tmp = Path(os.environ["TMPDIR"])
laser = os.environ["LASER"]
pin = os.environ["K_PIN"]
evidence = dict(compiler=pin, rust=os.environ["EXACT3_PIN"], host=platform.platform(),
                rustc=subprocess.check_output(["rustc","--version"],text=True).strip(), suites={})
jobs = {"text":["shared/text.lsrk","shared/text_test.lsrk"],
        "payload":["shared/text.lsrk","shared/artifact.lsrk","build/payload.lsrk","build/oracle/payload_test.lsrk"],
        "helpers":["shared/text.lsrk","vendor/base/text.lsrk","vendor/grants/text.lsrk",
                   "serve/serve.lsrk","serve/policy.lsrk","serve/effects.lsrk","serve/oracle/helper-tests.lsrk"]}

def project(name, files):
    d=tmp/name
    d.mkdir(exist_ok=True)
    for f in files:
        dest=Path(f).name if not f.startswith("vendor/") else f.replace("/","_")
        shutil.copyfile(f,d/dest)
    imports=[]
    parts=[]
    for f in files:
        path=Path(f)
        if (path.parent==Path("shared") or f=="build/payload.lsrk") and not f.endswith("_test.lsrk"):
            continue
        lines=path.read_text().splitlines(keepends=True)
        for line in lines:
            if line.startswith("from ") and line not in imports:
                imports.append(line)
        parts.append(path.name if not f.startswith("vendor/") else f.replace("/","_"))
    (d/"imports").write_text("".join(imports))
    (d/"make.py").write_text("""from pathlib import Path
src=Path('imports').read_text()
for f in """+repr(parts)+""":
    src+=''.join(l for l in Path(f).read_text().splitlines(keepends=True) if not l.startswith('from '))+'\\n'
Path('main.lsrk').write_text(src)
""")
    subprocess.run(["python3","-B","make.py"],cwd=d,check=True)
    return d

def mutate(file):
    selected=next((k for k,v in jobs.items() if file in v),None)
    assert selected
    stem=Path(file).stem
    d=project("mut-"+stem,jobs[selected])
    report=d/"mut.tsv"
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B make.py && "$LASER" test main.lsrk'
    report.unlink(missing_ok=True)
    r=subprocess.run(["kmutate",Path(file).name,"--root",".","--run",command,"--out",report],cwd=d)
    assert r.returncode in (0,1)
    rows=list(csv.DictReader(report.open(),delimiter="\t"))
    assert rows
    known=Path("shared/mutation-survivors.tsv")
    accepted=set()
    if known.exists():
        accepted={(r["file"],r["line"],r["change"]) for r in csv.DictReader(known.open(),delimiter="\t")}
    for row in rows:
        row["file"]=file
        if row["result"]!="refused":
            assert row["result"]=="SURVIVED" and (file,row["line"],row["was"]+" to "+row["became"]) in accepted,row
    with Path(f"shared/{stem}-mutations.tsv").open("w") as f:
        writer=csv.DictWriter(f,"file line class was became result".split(),delimiter="\t",lineterminator="\n",extrasaction="ignore")
        writer.writeheader()
        writer.writerows(rows)

if len(sys.argv)>1:
    assert sys.argv[1]=="mutate" and len(sys.argv)>2
    for f in sys.argv[2:]: mutate(f)
    sys.exit()

for name,files in jobs.items():
    d=project(name,files)
    def run(*cmd):
        commands.append(" ".join(str(c).replace(laser,"laser") for c in cmd))
        return subprocess.check_output(cmd,cwd=d,text=True)
    commands=[]
    r=test_report(run(laser,"test","main.lsrk","--json"), "main.lsrk")
    assert r["ok"] and r["passed"] and not r["fuel_exhausted"]
    assert set(r["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    wasm=json.loads(run(laser,"build","main.lsrk","--release","--lean","--target=wasm32","-o","run.wasm","--json"))
    shutil.copyfile("oracle/wasm.js",d/"wasm.js")
    n=int(run("node","wasm.js","run.wasm"))
    assert n==r["passed"] and wasm["ok"]
    evidence["suites"][name]=dict(commands=commands,inputs=files,per_arm=r["passed"],arms=r["arms"],wasm=n,
                                  approved=wasm["lean_approved"],residual=wasm["lean_total"]-wasm["lean_approved"])
    print(name,n)
Path("shared/evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
import rows
rows.verify(incremental=True)
