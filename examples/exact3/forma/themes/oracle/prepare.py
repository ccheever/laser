from pathlib import Path

local=Path('themes/oracle')

def prepare(c,stock):
    pass

def instrument(c,dst,example):
    for name in ('astryx','tailwind','shadcn'):
        path=dst/'import'/(name+'.rs')
        s=path.read_text()
        if name=='shadcn':
            s=s.replace('fn segments(', 'pub(crate) fn segments(')
        else:
            s=s.replace('enum Kind {','pub(crate) enum Kind {').replace('fn kind(', 'pub(crate) fn kind(')
        if name=='astryx':
            s+='\npub(crate) fn local_name(var:&str,prefix:&str)->String{\n'+s[s.index('let rest = var\n            .strip_prefix("--astryx-theme-")'):s.index('let report = |why:',s.index('for (var, value) in &local'))]+'name\n}\n'
        c.write(path,s)
    return example
