"""Rebuild just the changed module with its real providers for kmutate."""
from pathlib import Path as P
import os, sys, subprocess, json, shutil

web=P(os.environ.get('WEB_RESOURCES_ORIGIN','.')).resolve().parent
work=P(os.environ['TMPDIR'])
name=sys.argv[1]
body=P(name+'.lsrk').read_text()
if name=='closure':
    active=web/'active'
    auth=(active/'auth.lsrk').read_text()
    helper=auth[auth.index('fn web_active_index'):auth.index('@export_abi',auth.index('fn web_active_index'))]
    parts=[P('vendor/base/007/text.lsrk').read_text()]
    parts.extend((active/line).read_text() for line in (active/'order').read_text().splitlines()
                 if line.startswith('vendor/plan/'))
    parts.extend([helper,(active/'walk.lsrk').read_text()])
    (work/'walk.lsrk').write_text('\n'.join(parts))
elif name=='heading':
    shutil.copy(web/'shared/plan_view.lsrk',work)
    shutil.copy('vendor/base/007/text.lsrk',work)
    body='from "text.lsrk" import base_validate\n'+body
else: raise ValueError(name)
source=work/(name+'tests.lsrk')
source.write_text(body+'\n'+P('oracle/'+name+'.lsrk').read_text())
task=subprocess.run([os.environ['LASER'],'test',source,'--json','--native-timeout-ms','3600000'],capture_output=True,text=True)
if task.returncode:
    print(task.stderr,task.stdout[-2400:])
    raise SystemExit(1)
result=json.loads(task.stdout)
assert result['ok'] and not result['entry_errors'] and result['passed']
entry,=result['entries']
assert entry['status']=='complete' and P(entry['path']).resolve()==source.resolve()
print(name, result['passed'],flush=True)
