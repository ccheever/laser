"""Sweep isolated implementation copies against the frozen Rust observations."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from render import replay
from stage import stage

laser=os.environ["LASER"]
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()


def inputs():
    files=[Path(item) for item in Path("sources.order").read_text().splitlines()]
    files+=list(Path("vendor/base").glob("*.lsrk"))+list(Path("vendor/contract").glob("*.lsrk"))
    files+=[Path("../shared",f+".lsrk") for f in ("source_path","source_index","shift_capture","provenance")]
    files+=[Path(item) for item in ("../types.lsrk","vendor/host/launch.lsrk","sources.order",
          "oracle/replay.lsrk","oracle/render.py","oracle/vectors.jsonl","oracle/stage.py",
          "oracle/sweep.py","../checks/oracle/wasm.js")]
    return dict(compiler=subprocess.check_output([laser,"--version"],text=True).strip(),
                files={str(f):hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(files)})


def check():
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        dest=Path(tmp)
        source=dest/"trial.lsrk"
        output=dest/"trial.wasm"
        tests=replay()
        source.write_text(stage(dest,"replay",{})+"\n"+tests)
        subprocess.run([laser,"build",source,"--lean","--dev","--target=wasm32","-o",output],
                       check=True,stdout=subprocess.DEVNULL)
        n=subprocess.check_output(["node","../checks/oracle/wasm.js",output],text=True)
        assert int(n)==tests.count("pub fn test_")>0


def sweep():
    stamp=inputs()
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        os.environ["TMPDIR"]=tmp
        root=Path(tmp)/"work"
        group=root/"sources"
        for name in stamp["files"]:
            src=Path(name)
            dst=group/name
            dst.parent.mkdir(exist_ok=True,parents=True)
            shutil.copyfile(src,dst)
        result=[]
        for name in ("capture.lsrk","snapshot.lsrk","publication.lsrk","query.lsrk","shift.lsrk"):
            log=Path(tmp)/"cases.tsv"
            cmd=["kmutate","sources/"+name,"--root",".","--max","5","--jobs","2",
                 "--run",'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; cd sources && python3 oracle/sweep.py check',"--out",str(log)]
            p=subprocess.run(cmd,cwd=root)
            rows=log.read_text().splitlines()
            assert len(rows)>1 and p.returncode in (0,1),p
            if not result:
                result.append(rows[0])
            result.extend(rows[1:])
        assert stamp==inputs()
        Path("oracle/sweep.tsv").write_text("\n".join(result)+"\n")
        stamp["results"]=hashlib.sha256(Path("oracle/sweep.tsv").read_bytes()).hexdigest()
        Path("oracle/sweep.json").write_text(json.dumps(stamp,indent=2)+"\n")


if __name__=="__main__":
    if sys.argv[1:]==["check"]:
        check()
    else:
        sweep()
