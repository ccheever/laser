"""Keep production declarations unchanged. Select transitive definitions for a fast fault replay."""
from pathlib import Path
import os, re, subprocess, sys, tempfile

def focus(program):
    blocks={}
    imports=[]
    for part in re.split(r'\n(?=[^ \t\n])',program):
        if part.startswith('from '):
            imports.append(part.splitlines()[0])
        match=re.match(r'(?:pub )?(?:fn|record|const) (\w+)', part)
        if match:
            blocks[match[1]]=part
    live=set()
    todo=[k for k in blocks if k.startswith('test_cl_values_')]
    assert todo
    while todo:
        name=todo.pop()
        if name in live: continue
        live.add(name)
        for k in re.findall(r'\b\w+\b',blocks[name]):
            if k in blocks and k not in live: todo.append(k)
    return '\n'.join([part for k,part in blocks.items() if k in live])+'\n'

if __name__=='__main__':
    sys.path.insert(0,os.environ['CL_VALUES_DRIVER'])
    import check as c
    c.src=Path.cwd()
    raw=(c.src/'oracle/vectors.tsv').read_text()
    cases=c.tests(raw)
    selected={k:cases[k] for k in sys.argv[1:]}
    with tempfile.TemporaryDirectory(dir=c.work) as tmp:
        path=Path(tmp)/'check.lsrk'
        path.write_text(focus(c.program()+c.replay(selected)))
        (Path(tmp)/'types.lsrk').write_bytes((c.root/'types.lsrk').read_bytes())
        env=dict(os.environ)
        if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        sys.exit(subprocess.call([c.laser,'test',str(path)],cwd=tmp,env=env))
