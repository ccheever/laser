"""Run kmutate once per local implementation from a crate directory."""
from pathlib import Path
import os, shlex, subprocess, sys

directory=Path.cwd()
tool=Path(__file__).with_name("quick.py").resolve()
work=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"exact3-check"/"sweeps"/directory.name
work.mkdir(parents=True,exist_ok=True)
for path in sorted(directory.glob("*.lsrk")):
    if path.name in ("actor_v2.lsrk","tests.lsrk"):
        continue
    suite="generator" if directory.name=="wire" and path.stem in ("generate","table","project","rust","debug","debug_data") else "sources"
    command=shlex.join([sys.executable,str(tool),"oracle/"+suite])
    subprocess.run(["kmutate",path.name,"--root",str(directory),"--run",command,
                    "--jobs","1","--max","40","--seed","1","--timeout","90",
                    "--out",str(work/(path.stem+".tsv"))],check=False)
