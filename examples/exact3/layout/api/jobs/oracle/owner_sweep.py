"""Only the named persistent owner and its fixed inputs enter either stage."""
from pathlib import Path
import json, os, subprocess, sys
from retained import api, sources, digest

def record(name, path):
    from audit import counts
    pin=(api/"oracle/compiler-pin").read_text().strip()
    assert pin==(os.environ.get("K_PIN") or os.environ.get("LASER_PIN") or pin)
    inputs={k:digest(v.encode()) for k,v in sources(name).items()}
    for script in ("retained.py","wasm.mjs","owner_sweep.py"):
        inputs[script]=digest((Path("oracle")/script).read_bytes())
    return dict(**counts("owners/"+name+".lsrk",path),compiler=pin,inputs=inputs,
                tsv_sha256=digest(path.read_bytes()))

def verify_owners():
    for p in sorted(Path("owners").glob("*.lsrk")):
        path=Path("oracle/sweeps")/p.name
        data=record(p.stem,path.with_suffix(".lsrk.tsv"))
        assert data==json.loads(path.with_suffix(".json").read_text()),p
        print("Verified",p,data["refused"],"of",data["seeded"])

if __name__=="__main__":
    out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"layout-jobs"
    out.mkdir(parents=True,exist_ok=True)
    for name in sys.argv[1:]:
        path=out/(name+".lsrk.tsv")
        if not os.environ.get("REVIEW_TSV"):
            path.unlink(missing_ok=True)
            run=subprocess.run(["kmutate","owners/"+name+".lsrk","--root",".","--max","40","--jobs","2",
                "--fast",f"python3 -B oracle/retained.py {name} fast",
                "--run",f"python3 -B oracle/retained.py {name} build","--out",path],
                env=dict(os.environ,LA_API=str(api),TMPDIR=str(out)))
            assert run.returncode in (0,1) and path.exists()
        (out/(name+".json")).write_text(json.dumps(record(name,path),indent=2,sort_keys=True)+"\n")
