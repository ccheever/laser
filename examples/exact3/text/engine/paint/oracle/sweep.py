"""Repeat a bounded mutation sample only when its linked replay changes."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys

root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root.parent/'oracle'))
from groups import fragment, members, here
from run import compiler_pin
import section

def main():
    folder=root/'oracle'
    section.folder=folder
    section.scratch=folder/'vectors'
    plan=runpy.run_path(str(folder/'stage.py'))
    body,counts,hashes=section.replay(plan)
    if sys.argv[1:] == ['verify']:
        data=json.loads((root/'evidence.json').read_text())
        assert data['rungs']['2']['sha256']==hashes
    scratch=Path(os.environ['CARGO_TARGET_DIR'])/'paint_mutation'
    scratch.mkdir(parents=True,exist_ok=True)
    support='\n'.join(fragment(here/p) for p in plan['support'])
    paths=members('paint')
    cache=root/'mutation-cache.json'
    result=json.loads(cache.read_text()) if cache.exists() else {}
    command='python3 replay.py'
    recipe="""from pathlib import Path
import os, re, subprocess
s=Path('before').read_text()+re.sub(r'^from "[^"]+" import .+$','',Path('FILE').read_text(),flags=re.M)+Path('after').read_text()
Path('verify.lsrk').write_text(s)
subprocess.run([os.environ['LASER'],'test','verify.lsrk','--target=native64','--json'],check=True)
"""
    for i,path in enumerate(paths):
        if sys.argv[1:] and sys.argv[1]!='verify' and path.stem not in sys.argv[1:]: continue
        pre='\n'.join([support,*(fragment(p) for p in paths[:i])])+'\n'
        post='\n'+'\n'.join([*(fragment(p) for p in paths[i+1:]),body])
        program=recipe.replace('FILE',path.name)
        parts=[compiler_pin(),pre,path.read_text(),post,program,Path(__file__).read_text()]
        digest=hashlib.sha256('\0'.join(parts).encode()).hexdigest()
        if result.get(path.name,{}).get('digest')!=digest:
            dest=scratch/path.stem
            dest.mkdir(exist_ok=True)
            shutil.copy2(path,dest/path.name)
            for key,text in [('before',pre),('after',post),('replay.py',program)]:
                (dest/key).write_text(text)
            output=scratch/(path.name+'.tsv')
            probe=subprocess.run(['kmutate',path.name,'--root','.', '--run',command,'--jobs','2',
                '--max','10','--seed','1','--out',str(output)],cwd=dest)
            assert probe.returncode in (0,1)
            with output.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
            assert rows
            for row in rows:
                row.pop('source',None)
                row['file']='paint/'+path.name
            result[path.name]=dict(digest=digest,compiler=compiler_pin(),rows=rows)
            cache.write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
        print('sweep',path.name,len(result[path.name]['rows']),flush=True)
    if set(result)=={p.name for p in paths}:
        with (root/'mutation-sample.tsv').open('w') as f:
            w=csv.DictWriter(f,fieldnames=['file','line','class','was','became','result','seconds'],delimiter='\t',lineterminator='\n')
            w.writeheader()
            for path in paths: w.writerows(result[path.name]['rows'])

if __name__=='__main__':
    main()
