"""Run a subset of the committed K replay before rebuilding all three arms."""
import json, os, re, subprocess, sys, tempfile
from pathlib import Path

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as folder:
    os.environ['TMPDIR']=folder
    from stage import root,stage,work
    target=sys.argv[1]
    modules,tests={
        'storage':({'storage','scripts'},['storage','audit_storage','audit_routes']),
        'scripts':({'scripts','storage'},['audit_routes','audit_scripts','storage']),
        'lookup':({'lookup','scripts'},['audit_lookup']),
        'payload':({'retained','payload'},['audit_payload']),
        'range':({'range','retained'},['audit_range']),
    }[target]
    src=stage([p.name for p in root.glob('*.lsrk') if p.stem not in modules])
    src+='\n'.join((root/'oracle'/(name+'.lsrk')).read_text() for name in tests)
    if target in ('scripts','range'):
        from replay import cases
        src+='\n'+'\n'.join(case for case in cases() if case.startswith(f'pub fn test_web_design_{target}_'))
    names=re.findall(r'^pub fn (test_web_design_\w+)\(',src,re.M)
    assert names
    (work/'fast.lsrk').write_text(src)
    data=json.loads(subprocess.check_output([os.environ['LASER'],'test','fast.lsrk','--json'],cwd=work))
    entry,=data['entries']
    assert data['ok'] and entry['status']=='complete' and not data['entry_errors']
    assert sorted(names)==sorted(t['name'] for t in entry['tests'] if t['status']=='passed')
