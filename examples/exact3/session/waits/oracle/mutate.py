"""One kmutate candidate. Lean build and native replay from committed vectors."""
import re, subprocess, tempfile
from pathlib import Path
import check, replay
from check import d,env,laser,run

def program():
    # The wait functions under mutation call no dependency beyond these.
    text=check.join(small=True)
    types=(d/'types.lsrk').read_text()
    revs=check.replay(Path('oracle/revisions.tsv').read_text().splitlines())
    return '\n'.join([types,text,*revs,*replay.suite(small=True),Path('oracle/edges.lsrk').read_text()])

def verify(text):
    with tempfile.TemporaryDirectory(dir=d) as tmp:
        folder=Path(tmp)
        src=folder/'candidate.lsrk'
        src.write_text(text)
        log=run(laser,'build',src,'--dev','--lean','--emit-abi',folder)
        obj=Path(re.search(r'^  obj: (.+)$',log,re.M)[1])
        names=re.findall(r'^pub fn (test_ses_\w+)\(',text,re.M)
        assert names
        body=['#include "candidate.h"','#include <stdio.h>','int main(void){bool ok;']
        for name in names:
            body.append(f'if(laser_{name}(&ok)||!ok){{puts("FAIL {name}");return 1;}}')
        body.append('return 0;}')
        c=folder/'replay.c'
        c.write_text('\n'.join(body))
        run('clang','-O0',c,obj,'-lm','-o',folder/'driver')
        result=subprocess.run([folder/'driver'],timeout=5)
        return result.returncode==0
if __name__=='__main__':raise SystemExit(0 if verify(program()) else 1)

def suite():
    import csv,shutil,json
    shutil.copyfile('../types.lsrk',d/'types.lsrk')
    rows=[]
    for src in sorted(Path('.').glob('*.lsrk')):
        path=d/(src.stem+'.tsv')
        path.unlink(missing_ok=True)
        log=run('kmutate',src,'--root','.','--run','python3 oracle/mutate.py','--seed','41','--max','40','--jobs','2','--out',path,allow=True)
        print(log,flush=True)
        assert 'unchanged copy passed' in log
        with path.open() as f:
            current=list(csv.DictReader(f,delimiter='\t'))
        assert len(current)==40 and all(r['file']==src.name for r in current)
        rows+=current
    return summarize(rows)

def summarize(rows):
    import csv
    why=set()
    with Path('mutation-survivors.tsv').open() as f:
        for r in csv.DictReader(f,delimiter='\t'):
            assert r['reason']
            why.add((r['file'],r['line'],r['was'],r['became']))
    found=set()
    counts={}
    for r in rows:
        key=(r['file'],r['line'],r['was'],r['became'])
        if r['result']=='SURVIVED':found.add(key)
        else: assert r['result']=='refused',r
        result=counts.setdefault(r['file'],dict(seeded=0,refused=0))
        result['seeded']+=1
        result['refused']+=int(r['result']=='refused')
    assert found==why,(found,why)
    with Path('oracle/mutations.tsv').open('w') as f:
        writer=csv.DictWriter(f,fieldnames=[k for k in rows[0] if k!='seconds'],delimiter='\t',lineterminator='\n',extrasaction='ignore')
        writer.writeheader()
        writer.writerows(rows)
    return counts
