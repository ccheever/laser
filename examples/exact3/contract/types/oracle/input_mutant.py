"""Run only the staged K fixtures, from inside kmutate's private copy."""
import json
import os
from pathlib import Path
import subprocess
import sys

name=sys.argv[1]
text=Path("template").read_text()
if name!="expansion":
    assert text.count("// MUTATION SOURCE")==1
    text=text.replace("// MUTATION SOURCE",Path(name+".lsrk").read_text())
Path("probe.lsrk").write_text(text)
p=subprocess.run([os.environ["LASER"],"test","probe.lsrk","--json","--native-timeout-ms","360000"],
                 text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
try:
    result=json.loads(p.stdout)
    assert result["test_report_version"]==2 and result["entry_errors"]==0
    entry,=result["entries"]
    assert entry["status"]=="complete"
    assert result["passed"]+result["failed"]==(15 if name=="expansion" else 68)
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert result["ok"]==(result["failed"]==0)==(p.returncode==0)
except Exception:
    with open(os.environ["CT_MUTATION_ERRORS"],"a") as f:
        print(name,p.stdout[:350],file=f)
    raise
sys.exit(p.returncode)
