"""Build the selected replay directly from the disposable K copy."""
import json, os, re, subprocess, sys, tempfile
from pathlib import Path
from replay import stage,replay

groups={
    'growth': ['growth'],
    'lifetime': ['unpublished','a_fills','a_match','hiding'],
    'parity': ['mismatch','parity','style'],
    'alias': ['alias'],
    'dispatch': ['diagnostics','invalid','request','compile'],
}

def focused(root,focus):
    pieces=replay(root,{}).split('pub fn test_cli_component_cases_')
    body=(root/(focus+'.lsrk')).read_text()
    for part in pieces[1:]:
        if part.startswith(tuple(groups[focus])):
            body+='pub fn test_cli_component_cases_'+part
    return body

def check(root,focus):
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
        work=Path(d)
        source=stage(root,work)
        body=source+replay(root,{}) if focus=='all' else focused(root,focus)
        (work/'check.lsrk').write_text(body)
        cmd=[os.environ['LASER'],'test','check.lsrk','--json','--pilot-fuel','200000000']
        output=subprocess.check_output(cmd,cwd=work)
        report=json.loads(output)
        entry,=report['entries']
        assert report['ok'] and not report['failed'] and not report['fuel_exhausted']
        assert entry['status']=='complete' and entry['path']=='check.lsrk'
        names=re.findall(r'^pub fn (test_\w+)\(',body,re.M)
        assert report['passed']==len(names)>0
        assert sorted(names)==sorted(t['name'] for t in entry['tests'] if t['status']=='passed')

if __name__=='__main__':
    check(Path.cwd(),sys.argv[1])
