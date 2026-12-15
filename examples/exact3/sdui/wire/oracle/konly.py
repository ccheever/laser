"""Build and run the complete K test module from committed inputs."""
import os,subprocess
from pathlib import Path
src=Path.cwd()
s=Path(os.environ['TMPDIR'])
parts=Path("order").read_text().split()+["oracle/replay.lsrk","oracle/private.lsrk","oracle/committed.lsrk"]
(s/"wire.lsrk").write_text("\n".join(Path(x).read_text() for x in parts))
for args in (["test","wire.lsrk"],["verify","wire.lsrk","--lean"]):
    subprocess.run([os.environ["LASER"],*args],cwd=s,check=True)
