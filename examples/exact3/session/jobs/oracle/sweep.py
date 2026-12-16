"""Mutate only a changed owner. Keep the exact replay and compiler inputs."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from stage import stage
from render import replay

shell = """if [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi
python3 join.py && "$LASER" build entry.lsrk --lean --release --target=wasm32 -o entry.wasm && node wasm.js entry.wasm"""
join = """from pathlib import Path
lines=[]
for name in Path("files").read_text().split():
    lines.extend(Path(name).read_text().splitlines())
Path("entry.lsrk").write_text("\\n".join(sorted(lines,key=lambda x:not x.startswith("from ")))+"\\n")
"""


fresh={"payloads","schema","manifest","records"}
full=shell+' && "$LASER" test entry.lsrk --json'
def inputs(root,name):
    if name in fresh:
        for f in Path("vendor/base").glob("*.lsrk"):
            if f.stem in ("json","radix","pull"): continue
            shutil.copyfile(f,root/f.name)
        if name=="payloads":
            shutil.copyfile("jobs_rows.lsrk",root/"jobs_rows.lsrk")
        if name in ("manifest","schema"):
            from schema_input import schema
            schema(root,"replay",{})
    else:
        stage(root,"replay",{},legacy=name in ("workers","registry"),owners=False)
    files=[name+".lsrk"]
    shutil.copyfile(files[0],root/files[0])
    if name=="payloads":
        tests=Path("oracle/payload_tests.lsrk").read_text()
        (root/"helpers").write_text('from "number.lsrk" import base_digits\n')
        files.insert(0,"helpers")
    elif name in ("manifest","records","schema"):
        tests=Path("oracle",name+"_tests.lsrk").read_text()
        if name=="schema":
            provider=root/"jobs_schema.lsrk"
            code=provider.read_text()
            assert code.endswith(Path("schema.lsrk").read_text())
            (root/"helpers").write_text(code[:-len(Path("schema.lsrk").read_text())])
            provider.unlink()
            files.insert(0,"helpers")
        if name=="records":
            tests+="\n"  # preserve the separator in the sampled test module
            (root/"helpers").write_text('from "text.lsrk" import base_compare\n')
            files.insert(0,"helpers")
    elif name in ("workers","registry"):
        tests=Path("oracle/worker_tests.lsrk").read_text()
        split=tests.index("pub fn test_ses_jobs_tickets")
        if name=="registry":
            tests=tests[split:]
        else:
            tests=tests[:split]+"\n"+"\n".join("pub fn "+part for part in replay().split("pub fn ")
                                                if part.startswith("test_ses_jobs_walk_"))
            paint=Path("paint_requests.lsrk").read_text()
            handles=Path("handles.lsrk").read_text()
            (root/"helpers").write_text('from "number.lsrk" import base_digits\n'+
                paint[paint.index("fn ses_jobs_copy"):paint.index("fn ses_paint_value")]+
                handles[handles.index("fn ses_jobs_add"):handles.index("// K supplies")])
            files.insert(0,"helpers")
    else:
        tests=Path("oracle/ingress_tests.lsrk" if name=="ingress" else "oracle/declaration_tests.lsrk").read_text()
    (root/"tests").write_text(tests)
    (root/"files").write_text(" ".join(files+["tests"]))
    (root/"join.py").write_text(join)
    shutil.copyfile("../checks/oracle/wasm.js",root/"wasm.js")
    digest=hashlib.sha256((os.environ["K_PIN"]+shell).encode())
    if name in fresh: digest.update(full.encode())
    for f in sorted(root.iterdir()):
        digest.update(f.name.encode()+hashlib.sha256(f.read_bytes()).digest())
    return digest.hexdigest()


def sweep(name):
    cache=Path("oracle",name+"-sweep.json")
    results=cache.with_suffix(".tsv")
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    with tempfile.TemporaryDirectory(dir=target) as d:
        root=Path(d)
        key=inputs(root,name)
        data=json.loads(cache.read_text()) if cache.exists() else {}
        if data.get("inputs")!=key:
            command=["kmutate",name+".lsrk","--root",".","--run",shell,"--jobs","2","--max","40",
                     "--out",str(results.resolve())]
            command[command.index("--run"):command.index("--jobs")]=["--fast",shell,"--run",full]
            p=subprocess.run(command,cwd=d,env={**os.environ,"TMPDIR":str(target)})
            assert p.returncode in (0,1) and results.exists()
            data={"compiler_pin":os.environ["K_PIN"],"inputs":key,"results":hashlib.sha256(results.read_bytes()).hexdigest(),
                  "command":command[:-1]+[str(results)]}
            cache.write_text(json.dumps(data,indent=2)+"\n")
        assert data["results"]==hashlib.sha256(results.read_bytes()).hexdigest()
        rows=list(csv.DictReader(results.open(),delimiter="\t"))
        assert rows and all(r["file"]==name+".lsrk" and r["result"] in ("refused","SURVIVED") for r in rows)
        known={(r["line"],r["change"]) for r in csv.DictReader(Path("mutation-survivors.tsv").open(),delimiter="\t")
               if r["file"]==name+".lsrk" and r["reason"]}
        survivors={(r["line"],r["was"]+" to "+r["became"]) for r in rows if r["result"]=="SURVIVED"}
        assert survivors==known,survivors^known
        print(name,len(rows)-len(survivors),"mutations refused",flush=True)
        return dict(data,refused=len(rows)-len(survivors),equivalent=len(survivors))


if __name__=="__main__":
    import sys
    for file in sys.argv[1:]:
        sweep(file)
