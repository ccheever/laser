"""Mutate staged copies only. Release lookups have no text dependencies."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from render import replay


def sweep(name):
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        d=Path(tmp)
        shutil.copy("../types.lsrk",d)
        if name=="names.lsrk":
            tests=Path("oracle/names.lsrk").read_text()
            shutil.copy(name,d)
            names=[name]
        elif name=="releases.lsrk":
            # Keep the index sweep independent of the text and JSON providers.
            src=Path("oracle/hosts.lsrk").read_text()
            tests=src[src.index("@export_abi\npub fn test_ses_host_releases"):src.index("@export_abi\npub fn test_ses_host_wait")]
            (d/"header.lsrk").write_text('from "types.lsrk" import SesCapability, SesReleaseKey\nconst SES_HOST_NONE: u32=4294967295\n')
            shutil.copy(name,d)
            names=["header.lsrk",name]
        else:
            from providers import stage
            stage(d)
            for f in Path("sources.order").read_text().split():
                shutil.copy(f,d)
            names=[Path(f).name for f in Path("sources.order").read_text().split() if not f.startswith("vendor/")]
            tests=replay()
        (d/"vectors.lsrk").write_text("\n"+tests)
        command='cat '+ " ".join(names)+' vectors.lsrk > cases.lsrk && "$LASER" test cases.lsrk --pilot-fuel 200000000 --json'
        result=subprocess.run(["kmutate",str(d/name),"--root",tmp,"--run",command,"--timeout",os.getenv("SWEEP_TIMEOUT","600"),"--max",os.getenv("SWEEP_LIMIT","40"),
                         "--out",str(Path.cwd()/"oracle"/(name+".tsv"))]).returncode


        if result==0:
            from mutations import save
            save(name)
        return result


files=[f for f in Path("sources.order").read_text().split() if "/" not in f and f!="imports.lsrk"]
sys.exit(max(sweep(name) for name in (sys.argv[1:] or files)))
