"""Keep the html and runner bytes the unmodified tests opt into exporting."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import integrate as suite

work=suite.work
target=Path(os.environ['CARGO_TARGET_DIR'])

def collect(name):
    dst=work/name
    if dst.exists():shutil.rmtree(dst)
    dst.mkdir()
    env=dict(suite.env,EXACT_MODAL_OUTPUT=str(dst),EXACT_INITIALIZERS_PAGE=str(dst/'state.html'))
    stock=name=='stock-pages'
    tree=work/('stock' if stock else 'linked')
    if stock and not tree.exists():
        shutil.copytree(suite.root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-static-web',
         '--test','modal_derive','--test','state_inputs','--','--include-ignored']
    if stock:
        env['CARGO_TARGET_DIR']=str(target/'control')
    result=subprocess.run(cmd,cwd=tree,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    output=result.stdout
    (work/(name+'.log')).write_text(output)
    if result.returncode:
        raise RuntimeError(output[-1500:])
    from results import totals
    info=totals(output)
    assert info['passed'] and info['failed']==info['ignored']==0
    info.update(command=' '.join(cmd),sha256={},bytes={})
    for file in ('release.html','dev.html','state.html','runner.json'):
        data=(dst/file).read_bytes()
        info['bytes'][file]=len(data)
        info['sha256'][file]=hashlib.sha256(data).hexdigest()
    (work/(name+'.json')).write_text(json.dumps(info,indent=2)+'\n')
    return info

def verify():
    groups=['stock-pages','linked-pages']
    records={key:json.loads((work/(key+'.json')).read_text()) for key in groups}
    first,second=groups
    assert records[first]['sha256']==records[second]['sha256'],records
    for name in records[first]['sha256']:
        assert (work/first/name).read_bytes()==(work/second/name).read_bytes()
    return records

if __name__=='__main__':
    import sys
    print(collect(sys.argv[1]))
