from pathlib import Path
import subprocess,os,tempfile,sys
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
    suite=Path(tmp)/"mutation.lsrk"
    from source import joined
    suite.write_text(joined()+Path("oracle/vectors.txt").read_text()+(Path("oracle/linked.txt").read_text() if Path("oracle/linked.txt").exists() else "")+Path("oracle/private.lsrk").read_text())
    sys.exit(subprocess.call([os.environ["LASER"],"test",suite,"--json"]))
