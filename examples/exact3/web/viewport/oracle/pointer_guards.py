"""Replay all pointer truth tables against the three reported wrong programs."""
import json,os,subprocess
from pathlib import Path

mutants=[
    ('A3',187,'holds&6','holds&2',[4,6]),
    ('B1',188,'(~holds)&6','holds&6',[1,3,5,7]),
    ('B2',188,'(~holds)&6','(~holds)&2',[1,3]),
]

def check(work,body):
    def run(binary,masks):
        p=subprocess.run(['node','oracle/wasm.mjs',binary,'0','pointer'],capture_output=True,text=True)
        r=json.loads(p.stdout)
        assert p.returncode==int(bool(masks)) and r['calls']==8,(p.returncode,r)
        assert sorted(d['mask'] for d in r['mismatches'])==masks,r
        return r
    control=run(work/'viewport.wasm',[])
    rows=[json.loads(line) for line in Path('oracle/guards.jsonl').read_text().splitlines()]
    assert sorted(m[5] for op,f,_,_,_,m,_ in rows if op==14 and f==1280)==list(range(8))
    original=Path('topology.lsrk').read_text()
    assert body.count(original)==1
    results={}
    for name,line,old,new,masks in mutants:
        parts=original.splitlines(keepends=True)
        assert parts[line-1].count(old)==1
        parts[line-1]=parts[line-1].replace(old,new)
        src=work/(name+'.lsrk')
        binary=work/(name+'.wasm')
        src.write_text(body.replace(original,''.join(parts)))
        subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--release','--lean','-o',binary],
                       check=True,stdout=subprocess.DEVNULL)
        results[name]=dict(line=line,old=old,new=new,**run(binary,masks))
        print('Rejected',name,results[name],flush=True)
    return dict(control=control,mutations=results)
