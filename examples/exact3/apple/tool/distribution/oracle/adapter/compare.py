from pathlib import Path
import json,os,subprocess,sys
from suites import suites

work=Path(os.environ["TMPDIR"])
tree=work/"exact3"
control=suites(tree,work,"control")
(work/"control.json").write_text(json.dumps(control))
subprocess.run([sys.executable,"-B","oracle/adapter/run.py"],check=True)
