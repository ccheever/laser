"""Check the lane prerequisites and the full lead manifest independently."""
import os,sys,hashlib
import subprocess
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
for f in ('services','facts_update','journal_store','conditional','loans'):
    assert order.count('shared/'+f+'.lsrk')==1
Path(sys.argv[1]).write_text(body)
"""
    name='joined' if full else 'dependencies'
    path=tmp/(name+'.lsrk')
    result=report[name]={'command':'lead oracle/combined.py assemble, laser check '+path.name}
    p=subprocess.run([sys.executable,'-B','-c',code,path,name],cwd='..',text=True,stderr=subprocess.PIPE)
    if p.returncode:
        print(p.stderr,flush=True)
        result['error']=p.stderr.strip().splitlines()[-1]
        raise RuntimeError(result['error'])
    subprocess.run([os.environ['LASER'],'check',path],check=True,cwd=tmp)
    result['sha256']=hashlib.sha256(path.read_bytes()).hexdigest()
