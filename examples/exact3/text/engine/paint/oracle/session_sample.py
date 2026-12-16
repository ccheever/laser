"""Check the internal arena path in isolation with its own replay."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from session import root, scratch, fragment
from run import compiler_pin

def sample():
    before,after=(scratch/'exercise.lsrk').read_text().split(fragment(root/'session.lsrk'))
    recipe="""from pathlib import Path
import os, re, subprocess
body=re.sub(r'^from "[^"]+" import .+$','',Path("session.lsrk").read_text(),flags=re.M)
Path("check.lsrk").write_text(Path("before").read_text()+body+Path("after").read_text())
subprocess.run([os.environ["LASER"],"test","check.lsrk","--target=native64","--json"],check=True)
"""
    digest=hashlib.sha256('\0'.join([compiler_pin(),before,after,(root/'session.lsrk').read_text(),recipe,Path(__file__).read_text()]).encode()).hexdigest()
    cache=root/'session-sample.json'
    if cache.exists() and json.loads(cache.read_text())['digest']==digest:
        return json.loads(cache.read_text())
    stage=scratch/'session-mutation'
    stage.mkdir(exist_ok=True)
    for file,data in [('before',before),('after',after),('test.py',recipe)]:
        (stage/file).write_text(data)
    shutil.copy2(root/'session.lsrk',stage/'session.lsrk')
    output=scratch/'session.tsv'
    proc=subprocess.run(['kmutate','session.lsrk','--root','.', '--run','python3 test.py','--jobs','2',
        '--max','10','--seed','1','--out',str(output)],cwd=stage)
    assert proc.returncode in (0,1)
    with output.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==10
    for row in rows:
        row.pop('source',None)
    data=dict(digest=digest,compiler=compiler_pin(),rows=rows)
    cache.write_text(json.dumps(data,indent=2,sort_keys=True)+'\n')
    return data

if __name__=='__main__':
    sample()
