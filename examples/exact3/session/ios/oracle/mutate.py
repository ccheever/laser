from pathlib import Path
import subprocess,os,tempfile,sys
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
    suite=Path(tmp)/"mutation.lsrk"
    suite.write_text("".join(p.read_text()+"\n" for p in sorted(Path.cwd().glob("*.lsrk")))+Path("oracle/vectors.txt").read_text())
    sys.exit(subprocess.call([os.environ["LASER"],"test",suite,"--json"]))
