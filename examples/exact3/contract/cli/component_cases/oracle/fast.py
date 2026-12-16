import json, os, re, subprocess, sys, tempfile
from pathlib import Path
from replay import stage,replay
from sweep import groups

root=Path.cwd()
focus=sys.argv[1]
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
    work=Path(d)
    stage(root,work)
    pieces=replay(root,{}).split('pub fn test_cli_component_cases_')
    body=Path(focus+'.lsrk').read_text()
    prefixes=groups[focus]
    for part in pieces[1:]:
        if part.startswith(tuple(prefixes)):
            body+='pub fn test_cli_component_cases_'+part
    (work/'check.lsrk').write_text(body)
    cmd=[os.environ['LASER'],'test','check.lsrk','--json','--pilot-fuel','200000000']
    output=subprocess.check_output(cmd,cwd=work)
    report=json.loads(output)
    entry,=report['entries']
    assert report['ok'] and not report['failed'] and not report['fuel_exhausted']
    assert entry['status']=='complete' and entry['path']=='check.lsrk'
    assert report['passed']==len(re.findall(r'^pub fn test_',body,re.M))>0
