"""Run a single K replay against the committed oracle from a kmutate copy."""
from sources import sections,join
import subprocess,sys,tempfile,os
from pathlib import Path
files={'work':['lib','oracle/work','oracle/counts'],'refusal':sections['refusal']+['oracle/format','oracle/errors']}
files['vm']=sections['interp']+['oracle/evaluate','oracle/modules']
files['cli']=sections['cli']+['oracle/guest_cases','oracle/cli_cases','oracle/publication','oracle/diagnostics']
files['admission']=files['vm']+['oracle/limits']
files['guest']=sections['guest']+['oracle/guest_cases']
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'wb.lsrk'
    body=join(files[sys.argv[1]])
    if sys.argv[1]=='guest':
        import re
        traces=re.findall(r'(?m)^pub fn test_wb_guest_trace_.*\n\t.*',Path('oracle/publication.lsrk').read_text())
        assert traces
        body+='\n'+'\n'.join(traces)
    path.write_text(body)
    subprocess.run([os.environ['LASER'],'test',path],check=True)
