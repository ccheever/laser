"""Use the lead's manifest without staging any changes in sibling groups."""
import os,sys,hashlib
from pathlib import Path
import subprocess

def assemble(tmp,report):
    code="""import sys
from pathlib import Path
sys.path.insert(0,'oracle')
import combined
order=[]
body=combined.assemble(combined.manifest(),order)
for f in Path("data/join.list").read_text().splitlines():
    assert order.count("data/"+f)==1,f
assert order.count('types.lsrk')==1
Path(sys.argv[1]).write_text(body)
"""
    path=tmp/'joined.lsrk'
    subprocess.run([sys.executable,'-B','-c',code,path],cwd='..',check=True)
    subprocess.run([os.environ['LASER'],'check',path],check=True,cwd=tmp)
    report['joined']={'command':'lead oracle/combined.py assemble, laser check joined.lsrk',
                      'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
