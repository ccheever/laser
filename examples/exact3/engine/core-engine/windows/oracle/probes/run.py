"""Compare extra native probes with the check's two Cargo artifact sets."""
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess

root=Path(os.getenv("CE_WINDOWS_TMP") or Path(os.environ["CARGO_TARGET_DIR"])/"ce-windows")
names=["churn"]
if platform.system()=="Linux" and platform.machine()=="x86_64":
    names.append("length")
for name in names:
    answers=[]
    for build in (root,root/"diagnose"):
        exe=build/name
        args=json.loads((build/"link.json").read_text())
        subprocess.run(["rustc","--edition=2021","-O",Path(__file__).with_name(name+".rs"),
                        *args,"-o",exe],check=True)
        data=subprocess.check_output([exe])
        answers.append(data)
        (build/(name+".txt")).write_bytes(data)
    assert answers[0] and answers[0]==answers[1],name
    print(name,len(answers[0].splitlines()),hashlib.sha256(answers[0]).hexdigest(),flush=True)
