"""Join a copy of the core and project the functions reached by one oracle suite."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

root=Path(__file__).resolve().parents[1]
def manifest(base, path):
    return [base / p for p in (base/path).read_text().splitlines() if p and not p.startswith('#')]

def library():
    files=manifest(root.parent,'base/join')
    files += [root/'vendor/game/data'/(f+'.lsrk') for f in ('reader','codec','shape')]
    files += manifest(root,'join') + [root/'commands.lsrk']
    return ''.join(f.read_text() for f in files)

def project(src, pattern):
    declarations={}
    for m in re.finditer(r'^(?:pub )?(?:fn|const|record|sum) (\w+).*\n(?:\t.*\n)*',src,re.M):
        name=m[1]
        assert name not in declarations,name
        declarations[name]=m[0]
    wanted={name for name in declarations if re.match('test_gc_events_('+pattern+')',name)}
    assert wanted,pattern
    queue=list(wanted)
    while queue:
        for ref in re.findall(r'\b\w+\b',declarations[queue.pop()]):
            if ref in declarations and ref not in wanted:
                wanted.add(ref)
                queue.append(ref)
    return ''.join(body for name,body in declarations.items() if name in wanted)

if __name__=='__main__':
    group=sys.argv[1]
    suite={'loan':'loan_|kind','wire':'wire_|kind|bad_|slot|anchor|stale','state':'state_|admit','contacts':'contact_|slot|anchor|trim','development':'topics|cap|dev','commands':'cap|dev'}[group]
    files=['replay','vectors']
    if group=='state': files.append('admissions')
    files.append({'contacts':'contact','commands':'development'}.get(group,group)+'_limits')
    src=library()+''.join((root/'oracle'/(f+'.lsrk')).read_text() for f in files)
    with tempfile.TemporaryDirectory() as work:
        path=Path(work)/'probe.lsrk'
        path.write_text(project(src,suite))
        sys.exit(subprocess.call([os.environ['LASER'],'test',path],cwd=work))
