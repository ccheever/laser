"""Run the committed tests reaching a selected implementation, with their K callees."""
import os, re, sys, tempfile, subprocess
from pathlib import Path
from join import join
from replay import probes,replay

def select(code,focus):
    decls={}
    for m in re.finditer(r'^(?:pub )?(?:fn|const|record|sum) (\w+)[^\n]*(?:\n\t[^\n]*)*',code,re.M):
        decls[m[1]]=m[0]
    def closure(start):
        seen=set()
        pending=list(start)
        while pending:
            name=pending.pop()
            if name in seen or name not in decls:continue
            seen.add(name)
            pending.extend(re.findall(r'\b\w+\b',decls[name]))
        return seen
    wanted=set(re.findall(r'^(?:pub )?(?:fn|const|record|sum) (\w+)',Path(focus).read_text(),re.M))
    original=os.environ.get('HW_SOURCE')
    if original:
        def pieces(source):
            return {m[1]:m[0] for m in re.finditer(r'^(?:pub )?(?:fn|const|record|sum) (\w+)[^\n]*(?:\n\t[^\n]*)*',source,re.M)}
        before=pieces((Path(original)/focus).read_text())
        changed={k for k,v in pieces(Path(focus).read_text()).items() if before.get(k)!=v}
        if changed:
            # An uncovered fault must survive. Never fail on an empty selection.
            if not any(closure([name]) & changed for name in decls if name.startswith('test_hw_')):
                return code
            wanted=changed
    names=set()
    for name in decls:
        if name.startswith('test_hw_'):
            deps=closure([name])
            if deps & wanted:names.update(deps)
    assert any(x.startswith('test_') for x in names),focus
    return '\n\n'.join(d for k,d in decls.items() if k in names)+'\n'

def suite():
    text=join()+'\n'+replay(Path('oracle/vectors.txt').read_text())
    if Path('oracle/answers.txt').exists():text+=probes(Path('oracle/answers.txt').read_text())
    if Path('oracle/plain.txt').exists():text+=probes(Path('oracle/plain.txt').read_text())
    return text+'\n'+'\n'.join(p.read_text() for p in sorted(Path('oracle').glob('*.lsrk')))
if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
        f=Path(d)/'focused.lsrk'
        f.write_text(select(suite(),sys.argv[1]))
        sys.exit(subprocess.call([os.environ['LASER'],'test',f]))
