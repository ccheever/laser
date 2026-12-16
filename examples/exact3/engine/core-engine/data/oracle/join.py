"""Check the lane prerequisites and the full lead manifest independently."""
import os,sys,hashlib
import subprocess,shutil,tempfile
from pathlib import Path

def assemble(tmp,report,full):
    code="""import sys
from pathlib import Path
sys.path.insert(0,'oracle')
import combined
order=[]
groups=combined.manifest()
if sys.argv[2]=='dependencies':
    selected={'data'}
    for g in reversed(groups):
        if g['group'] in selected and g['needs']!='-':
            selected.update(g['needs'].split(','))
    groups=[g for g in groups if g['group'] in selected]
body=combined.assemble(groups,order)
for f in Path("data/join.list").read_text().splitlines():
    assert order.count("data/"+f)==1,f
assert order.count('types.lsrk')==1
for f in ('services','facts_update','journal_store','conditional'):
    assert order.count('shared/'+f+'.lsrk')==1
Path(sys.argv[1]).write_text(body)
"""
    name='joined' if full else 'dependencies'
    path=tmp/(name+'.lsrk')
    result=report[name]={'command':'lead oracle/combined.py assemble, laser check '+path.name}
    with tempfile.TemporaryDirectory(dir=tmp) as scratch:
        root=Path('..').resolve()
        mount=root/'snapshot/mount.lsrk'
        # The snapshot owner is private to this module. Flattening it
        # alongside the shared record requires a distinct local name.
        if (full and mount.exists() and 'owner CeProjection:' in mount.read_text()
                and 'pub record CeProjection:' in (root/'types.lsrk').read_text()):
            original=mount.read_text()
            assert original.count('CeProjection')==1
            root=shutil.copytree(root,Path(scratch)/'core-engine')
            (root/'snapshot/mount.lsrk').write_text(original.replace(
                'owner CeProjection:', 'owner CeSnapshotProjection:'))
            result['private_owner']='snapshot/mount.lsrk CeProjection -> CeSnapshotProjection'
        p=subprocess.run([sys.executable,'-B','-c',code,path,name],cwd=root,text=True,stderr=subprocess.PIPE)
    if p.returncode:
        print(p.stderr,flush=True)
        result['error']=p.stderr.strip().splitlines()[-1]
        raise RuntimeError(result['error'])
    subprocess.run([os.environ['LASER'],'check',path],check=True,cwd=tmp)
    result['sha256']=hashlib.sha256(path.read_bytes()).hexdigest()
