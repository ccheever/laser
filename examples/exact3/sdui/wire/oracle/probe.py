"""Join a test and its transitive K dependencies from the current copy."""
import os, re, subprocess, sys, tempfile
from pathlib import Path
def read(x):
    text=Path(x).read_text()
    if len(sys.argv)>2 and x==sys.argv[2]:
        start=int(sys.argv[3])
        old,new=sys.argv[4:6]
        assert text[start:start+len(old)]==old
        text=text[:start]+new+text[start+len(old):]
    return text
src='\n'.join(read(x) for x in Path('order').read_text().split()+['oracle/replay.lsrk','oracle/private.lsrk','oracle/committed.lsrk'])
blocks=re.split(r'(?m)(?=^(?:pub )?fn )',src.replace('@export_abi\n',''))
# Hoist record and constant declarations from every file in the join.
decls=re.findall(r'(?m)^(?:record \w+:\n(?:\t[^\n]*\n)+|const [^\n]+\n)',src)
def scrub(s):
    return re.sub(r'(?m)^(?:record \w+:\n(?:\t[^\n]*\n)+|const [^\n]+\n)','',s)
fns={re.match(r'(?:pub )?fn (\w+)',x)[1]:scrub(x) for x in blocks[1:]}
selected={x for x in fns if re.match('test_('+sys.argv[1]+')',x)}
assert selected
todo=list(selected)
while todo:
    s=fns[todo.pop()]
    for dep in re.findall(r'\b(\w+)\(',s):
        if dep in fns and dep not in selected:
            selected.add(dep)
            todo.append(dep)
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'probe.lsrk'
    p.write_text('\n'.join(decls+[v for k,v in fns.items() if k in selected]))
    if "--native" in sys.argv:
        subprocess.run([os.environ['LASER'],'build','probe.lsrk','--dev','--lean','--emit-abi','abi','--static-lib','probe.a'],cwd=d,stdout=subprocess.DEVNULL,check=True)
        calls=[f'if (laser_{name}(&v) || !v) {{puts("FAIL {name}"); return 1;}}'
               for name in sorted(selected) if name.startswith('test_')]
        assert calls
        (p.parent/'test.c').write_text('#include "abi/probe.h"\n#include <stdio.h>\nint main(void){bool v;\n'+'\n'.join(calls)+'\nreturn 0;}')
        subprocess.run([os.environ.get("CC","cc"),'test.c','probe.a','-lm','-o','test'],cwd=d,check=True)
        sys.exit(subprocess.run([str(p.parent/'test')],cwd=d).returncode)
    sys.exit(subprocess.run([os.environ['LASER'],'test',p.name],cwd=d).returncode)
