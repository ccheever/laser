from pathlib import Path
import re,sys
def prefix(root,body,join,vendor):
    from groups import sources,vendor_deps,PLAN_ROWS,CHECKED_MODULES,builder_sources
    files=[root/'vendor'/(k+'.lsrk') for k in vendor_deps['styles'] if k.startswith(('kernel/','num/'))]
    for g in ['tags','locales','values','styles','transforms']:
        files+=sources(root/g)
    files+=[p for p in sources(root/'expressions') if p.is_relative_to(root/'expressions/vendor/plan')]
    files+=[root/'vendor'/(k+'.lsrk') for k in (*PLAN_ROWS,*CHECKED_MODULES)]
    files+=sorted(p for p in (root/'shared').glob('*.lsrk') if not p.stem.endswith('_test'))
    files+=[root/'controls/view.lsrk',root/'controls/fields.lsrk']
    files+=sorted((root/'expressions').glob('*.lsrk'))+[root/'vendor/base/table.lsrk']
    files+=[root/'components/regions.lsrk']
    files+=vendor
    from shared import route_sources
    _,typed=route_sources(root)
    raw=typed+'\n'+join.library(syntax=True)+'\n'+'\n'.join(join.joined(p).expandtabs(2) for p in files)
    from groups import syntax_guards
    _,guard=syntax_guards(body)
    raw+='\n'+guard
    declarations=join.joined(root/'types.lsrk')
    blocks={}
    for part in re.split(r'\n(?=[^ \t\n])',raw.replace(declarations,'')):
        m=re.match(r'(?:pub )?(?:fn|const|record|sum) (\w+)',part)
        if m: blocks[m[1]]=part
    # Resolve repeated Plan dependencies before checking the builder
    # against the same declarations the standalone join will import.
    _,builder=builder_sources(root,'\n'.join(blocks.values()))
    for part in re.split(r'\n(?=[^ \t\n])',builder):
        m=re.match(r'(?:pub )?(?:fn|const|record|sum) (\w+)',part)
        if m: blocks[m[1]]=part
    live=set()
    todo=[body]
    while todo:
        for name in re.findall(r'\b\w+\b',todo.pop()):
            if name in blocks and name not in live:
                live.add(name)
                todo.append(blocks[name])
    return declarations+'\n'+'\n'.join(b for name,b in blocks.items() if name in live)+'\n'

