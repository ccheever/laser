"""Run committed test functions with their transitive K declarations."""
import re

declaration=re.compile(r'(?m)^(?:@\w+\n)*(?:pub )?(?:fn|record|sum|const) (\w+)')
def select(path,quick,body):
    sites=list(declaration.finditer(body))
    blocks={m[1]:body[m.start():sites[i+1].start() if i+1<len(sites) else None] for i,m in enumerate(sites)}
    assert len(blocks)==len(sites)
    refs={name:set(re.findall(r'\b\w+\b',block)) & blocks.keys() for name,block in blocks.items()}
    def closure(names):
        found=set()
        stack=list(names)
        while stack:
            n=stack.pop()
            if n in found: continue
            found.add(n)
            stack.extend(refs[n]-found)
        return found
    owned=set(declaration.findall(path.read_text()))
    selected=set()
    seen=set()
    def priority(name):
        if not name.startswith('test_'): return 0
        if name.startswith('test_web_windows_boundary_'): return 1
        return 2
    order=sorted(blocks,key=priority)
    for name in order:
        if not name.startswith('test_'): continue
        need=closure([name])
        uses=need & owned
        if not uses: continue
        if quick and uses<=seen and not name.startswith('test_web_windows_boundary_'): continue
        selected.update(need)
        seen.update(uses)
    assert seen,path
    joined=''.join(blocks[name] for name in order if name in selected)
    used=set(re.findall(r'\b\w+\b',joined))
    imports=''
    for line in body[:sites[0].start()].splitlines():
        if not line.startswith('from '): continue
        src,names=line.split(' import ')
        keep=[n for n in names.split(', ') if n in used]
        if keep: imports+=src+' import '+', '.join(keep)+'\n'
    return imports+joined


def stage(folder,path,body):
    # The copy needs only this unchanged implementation, its selected
    # tests and their dependencies. Check reconstruction byte for byte.
    import shutil
    from probe import declarations,render
    folder.mkdir(parents=True,exist_ok=True)
    shutil.copy(path,folder)
    shutil.copy('oracle/probe.py',folder)
    text=path.read_text()
    for mode in ['quick','all']:
        original=select(path,mode=='quick',body)
        template=original
        for name,part in declarations(text).items():
            if part in template: template=template.replace(part,'#include '+name,1)
        assert '#include ' in template and render(template,text)==original,path
        for module in ('types','digest'):
            if f'from "{module}.lsrk"' in original:
                shutil.copy(folder.parent.parent/(module+'.lsrk'),folder)
        (folder/(mode+'.template')).write_text(template)
