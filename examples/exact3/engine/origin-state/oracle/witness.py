"""Wrap entry bodies in the disposable integration copy, including mutants."""
from pathlib import Path
import re
from join import S

def bindings():
    (S/'audit').mkdir(exist_ok=True)
    for name in ('time','state'):
        src=(S/name/(name+'.rs')).read_text()
        def mark(m):
            # Initialization and checking the collection threshold cannot
            # establish that the adapter computed the requested result.
            stmt='crate::audit::hit();'
            if 'ostimeos_place(' in m[0]:
                stmt+=' if crate::audit::perturb() { out_ret = !out_ret; }'
            if 'ostimeos_field(' in m[0]:
                stmt+=' if crate::audit::perturb() { out_ret = 0; }'
            if 'method0(' in m[0]:
                stmt='if !matches!(arg_op, 0 | 56 | 57) { '+stmt+' }'
            return m[0]+'\n        '+stmt
        src,n=re.subn(r'(?m)^ +let (?:st|pair) = unsafe \{ (?:ostimeos_\w+|method\d+)\(.*\) \};$',mark,src)
        assert n==(5 if name=='state' else 10),(name,n)
        (S/'audit'/(name+'.rs')).write_text(src)

def instrument(s, entries):
    edits=[]
    for m in re.finditer(r'(?m)^(    |)(pub )?fn (\w+)',s):
        indent,public,method=m.groups()
        owner=''
        if indent:
            owner=re.findall(r'(?m)^impl (?:Default for )?(\w+)',s[:m.start()])[-1]+'::'
        if not public and owner not in ('Run::','Shape::','OriginState::','Place::') and method!='posix_locale':
            continue
        if method=='sync': continue
        name=owner+method
        assert name not in entries,name
        entries.add(name)
        left=s.index('{',m.end())+1
        right=s.index('\n'+indent+'}',left)
        edits.extend([(left,'crate::audit::entry("'+name+'", || {'),(right,'\n'+indent+'})')])
    for pos,code in reversed(edits):
        s=s[:pos]+code+s[pos:]
    return s.replace('"/time/time.rs"','"/audit/time.rs"')
