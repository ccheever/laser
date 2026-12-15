"""Run a single K replay against the committed oracle from a kmutate copy."""
from sources import sections,join
import subprocess,sys,tempfile,os
from pathlib import Path
files={'work':['lib','oracle/work','oracle/counts'],'refusal':sections['refusal']+['oracle/format','oracle/errors']}
files['vm']=sections['interp']+['oracle/evaluate','oracle/modules']
files['cli']=sections['cli']+['oracle/cli_cases','oracle/publication','oracle/diagnostics']
files['admission']=files['vm']+['oracle/limits']
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'wb.lsrk'
    path.write_text(join(files[sys.argv[1]]))
    subprocess.run([os.environ['LASER'],'test',path],check=True)
