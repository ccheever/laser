"""Run after ./check.sh isolated to inspect the unsupported URL cases."""
import os, subprocess
from pathlib import Path
work=Path(os.environ['CARGO_TARGET_DIR'])/'web_modules'
import json
args=json.loads((work/'oracle-libs.json').read_text())
cmd=['rustc','--edition=2021','oracle/origins.rs',
     *args,'-L',str(work),'-lstatic=webmodules','-o',str(work/'origins')]
if subprocess.run(cmd,env=dict(os.environ,TMPDIR=str(work))).returncode: raise SystemExit(2)
p=subprocess.run([work/'origins'],capture_output=True,text=True)
Path('oracle/origins.tsv').write_text(p.stdout)
print(p.stdout+p.stderr,end='')
raise SystemExit(p.returncode)
