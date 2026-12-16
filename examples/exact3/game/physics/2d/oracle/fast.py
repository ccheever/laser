"""Native comparison restricted to the mutated module's dependency closure."""
import re
from pathlib import Path
from replay import minimal
from audit import compare

def fast(code,rows,s,run,laser,file):
    names=set(re.findall(r'(?m)^(?:pub )?fn (\w+)\(',Path(file).read_text()))
    # Find the public calls reaching a declaration in this file, including
    # files that only define helpers. Keep each such entry's entire corpus.
    selected=set()
    for op in sorted({r[0] for r in rows}):
        deps=minimal(code,[[op]])
        if names.intersection(re.findall(r'(?m)^(?:pub )?fn (\w+)\(',deps)):
            selected.add(op)
    cases=[r for r in rows if r[0] in selected]
    assert cases,file
    program=minimal(code,cases)
    (s/'focused.lsrk').write_text(program)
    run(laser,'build','focused.lsrk','--dev','--lean','--emit-abi','abi')
    run('clang','-O0','-fPIC','-shared','-ffp-contract=off','abi/focused.c','-lm','-o','audit.so')
    compare(program,cases,s,header_name='focused.h',first_failure=True)

def trial(focused):
    import json,os,subprocess
    from minimum import expected
    from join import join,write_graph
    home=Path(os.environ['KMUTATE_ROOT'])/'work'
    home.mkdir(exist_ok=True)
    def run(*args):
        subprocess.run(args,cwd=home,check=True)
    code=join(plan=True,admit=True)
    main,other=expected(list(map(json.loads,Path('oracle/vectors.jsonl').read_text().splitlines())),False)
    rows=main+other+list(map(json.loads,Path('oracle/transport.jsonl').read_text().splitlines()))
    laser=os.environ['LASER']
    if focused:return fast(code,rows,home,run,laser,os.environ['P2_FILE'])
    write_graph(home,code)
    run(laser,'build','graph/p2.lsrk','--dev','--lean','--emit-abi','abi')
    run('clang','-O0','-fPIC','-shared','-ffp-contract=off','abi/p2.c','-lm','-o','audit.so')
    compare(code,rows,home,first_failure=True)

if __name__=='__main__':
    import sys
    assert sys.argv[1:] in (['focused'],['audit'])
    trial(sys.argv[1]=='focused')
