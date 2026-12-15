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
    return '\n'.join([types,text,*revs,*replay.suite(),Path('oracle/edges.lsrk').read_text()])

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
