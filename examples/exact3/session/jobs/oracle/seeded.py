"""Replay fixed regressions in isolation, retaining only successful refusals."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
from render import replay
from stage import stage


def check():
    cache=Path("oracle/seeded.json")
    seeds=Path("oracle/seeds.tsv").read_text().splitlines()
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as d:
        dest=Path(d)
        stage(dest,"replay",{},legacy=True)
        program="\n".join(Path(p).read_text() for p in ("paint_requests.lsrk","handles.lsrk"))
        tests=replay().split("pub fn test_ses_jobs_launch")[0]
        tests+="\n".join("pub fn "+s for s in replay().split("pub fn ") if s.startswith("test_ses_jobs_")
                           and s.split("(")[0].split("_")[-1].isdigit() and not s.startswith("test_ses_jobs_walk_"))
        suite=dest/"fixed.lsrk"
        runner=Path("../checks/oracle/wasm.js").resolve()
        sha=hashlib.sha256((os.environ["K_PIN"]+program+tests+str(seeds)).encode())
        for f in [Path(__file__),runner,*sorted(dest.glob("*.lsrk"))]:
            sha.update(f.read_bytes())
        key=sha.hexdigest()
        if cache.exists():
            saved=json.loads(cache.read_text())
            if saved["inputs"]==key and saved["refused"]==seeds:
                return saved
        def run(code,changed):
            suite.write_text(code+"\n"+tests)
            subprocess.run([os.environ["LASER"],"build",suite,"--lean","--target=wasm32","--release","-o",dest/"test.wasm"],
                           stdout=subprocess.DEVNULL,check=True)
            p=subprocess.run(["node",runner,dest/"test.wasm"],capture_output=True,text=True)
            if changed:
                assert p.returncode and "test_ses_jobs_" in p.stderr,(changed,p.stdout,p.stderr)
            else:
                assert p.returncode==0 and int(p.stdout)==tests.count("pub fn test_"),p.stderr
        run(program,None)
        for seed in seeds:
            old,new=seed.split("\t")
            assert old in program
            run(program.replace(old,new,1),seed)
            print("refused",old,flush=True)
        saved=dict(inputs=key,refused=seeds,command="laser build fixed.lsrk --lean --target=wasm32 --release -o test.wasm && node wasm.js test.wasm")
        cache.write_text(json.dumps(saved,indent=2)+"\n")
        return saved


if __name__=="__main__":
    check()
