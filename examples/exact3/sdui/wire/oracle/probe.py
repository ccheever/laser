"""Join a test and its transitive K dependencies from the current copy."""
import os, re, subprocess, sys, tempfile
from pathlib import Path
src='\n'.join(Path(x).read_text() for x in Path('order').read_text().split()+['oracle/replay.lsrk','oracle/private.lsrk','oracle/committed.lsrk'])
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
    sys.exit(subprocess.run([os.environ['LASER'],'test',p.name],cwd=d).returncode)
