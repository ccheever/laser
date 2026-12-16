"""Sweep a portable replay without rebuilding the Rust oracle per fault."""
import hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path
import run

here=Path(__file__).resolve().parent
def digest(b):
    return hashlib.sha256(b).hexdigest()

def sweep(names, refresh):
    with tempfile.TemporaryDirectory() as temp:
        stage=Path(temp)
        for file in names:
            key=Path(file).stem
            src=(here.parent/file).read_text()
            core=file in (here.parent/"SOURCES.txt").read_text().splitlines()[:5]
            replay=run.code(core)+"\n"+run.tests(core)
            assert replay.count(src)==1
            base=replay.replace(src,"\n// Mutation target\n")
            (stage/file).write_text(src)
            (stage/"fixture").write_text(base)
            shutil.copy(run.root/"oracle/wasm.mjs",stage)
            shell="""python3 -B -c 'from pathlib import Path as P; P("trial.lsrk").write_text(P("fixture").read_text().replace("\\n// Mutation target\\n",P("%s").read_text()))' && "$LASER" build trial.lsrk --target=wasm32 --lean --dev -o trial.wasm --json && node wasm.mjs trial.wasm"""%file
            stamp=digest((os.environ['K_PIN']+shell+replay).encode()+(stage/"wasm.mjs").read_bytes()+Path(__file__).read_bytes())
            saved=here/(key+".sweep")
            if not refresh:
                assert saved.read_text().splitlines()[0]==stamp,file
                continue
            cmd=["kmutate",file,"--root",".","--jobs","2","--max","40","--timeout","120","--run",shell,"--out",str(Path(temp).parent/(key+".tsv"))]
            res=subprocess.run(cmd,cwd=stage)
            log=(Path(temp).parent/(key+".tsv")).read_text()
            assert res.returncode in (0,1) and log
            saved.write_text(stamp+"\n"+log)
            (stage/file).unlink()
if __name__=="__main__":
    sweep(sys.argv[1:] or (here.parent/"SOURCES.txt").read_text().splitlines(),True)
