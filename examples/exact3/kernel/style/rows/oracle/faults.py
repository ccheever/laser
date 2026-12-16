"""Refuse explicit faults by actually running the changed K on the oracle."""
import csv, hashlib, json, os, subprocess, tempfile
from pathlib import Path
import run

here=Path(__file__).parent
def check(core, refresh=False):
    base=run.code(core)
    fixture=run.tests(core)
    commands=[]
    with (here/"mutations.tsv").open() as stream:
        for name,a,b in csv.reader(stream,delimiter="\t"):
            if name.startswith("extra_")!=core:
                assert a!=b and base.count(a)==1,(name,a,base.count(a))
                commands.append((name,a,b))
    marker=here/("core.json" if core else "extended.json")
    compiler=os.environ["K_PIN"]
    node=Path("oracle/wasm.mjs")
    stamp=hashlib.sha256((base+fixture+compiler+json.dumps(commands)).encode()+node.read_bytes()+Path(__file__).read_bytes()).hexdigest()
    if not refresh and marker.exists():
        saved=json.loads(marker.read_text())
        if saved["stamp"]==stamp:
            assert list(saved["refused"])==[x[0] for x in commands]
            return saved
    results={}
    with tempfile.TemporaryDirectory() as tmp:
        k=Path(tmp)/"candidate.lsrk"
        wasm=k.with_suffix(".wasm")
        for name,a,b in [("control","","")]+commands:
            k.write_text((base.replace(a,b) if a else base)+"\n"+fixture)
            cmd=[os.environ["LASER"],"build",str(k),"--lean","--dev","--target=wasm32","-o",str(wasm),"--json"]
            subprocess.run(cmd,check=True,stdout=subprocess.DEVNULL)
            p=subprocess.run(["node",node,wasm],capture_output=True,text=True,timeout=60)
            if not a:
                assert p.returncode==0 and json.loads(p.stdout),p.stderr
                continue
            assert p.returncode!=0 and "AssertionError" in p.stderr and "laser_test_" in p.stderr,(name,p.stderr)
            results[name]=next(line.strip() for line in p.stderr.splitlines() if "laser_test_" in line)
            if len(results)%10==0:print("refused",len(results),flush=True)
    data=dict(stamp=stamp,compiler=compiler,command="laser build candidate.lsrk --lean --dev --target=wasm32 -o candidate.wasm --json && node oracle/wasm.mjs candidate.wasm",refused=results)
    marker.write_text(json.dumps(data,indent=2)+"\n")
    return data

if __name__=="__main__":
    import sys
    check("core" in sys.argv,True)
