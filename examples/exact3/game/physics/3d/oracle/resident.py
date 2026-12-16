"""Compile the private native owner from the same portable tree definitions."""
from pathlib import Path
import re,hashlib

def source(production):
    owner=Path('broad/owner.lsrk').read_text()
    # A native owner is its own entry. Keep the ordinary ABI on the
    # portable library and gather only reachable declarations here.
    declarations={}
    for m in re.finditer(r'(?m)^(?:pub )?(?:fn|record|const) (\w+)[^\n]*\n(?:\t[^\n]*\n|\n)*',production):
        assert m[1] not in declarations,m[1]
        declarations[m[1]]=m[0].removeprefix('pub ')
    def refs(text):
        return set(re.findall(r'\b\w+\b',text)).intersection(declarations)
    used=refs(owner)
    while extra:=set().union(*(refs(declarations[name]) for name in used))-used:
        used.update(extra)
    return '\n'.join(value for name,value in declarations.items() if name in used)+'\n'+owner

def compile_owner(production,name="broad"):
    from check import run,build,laser
    text=source(production)
    (build/'resident.lsrk').write_text(text)
    run(laser,'build','resident.lsrk','--owner','P3ResidentTree','--release','--lean','--emit-abi','resident_abi','--static-lib','libresident.a')
    (build/'bindings.rs').write_text('include!("abi/'+name+'.rs");\npub mod resident {include!("resident_abi/resident.rs");}\n')
    return {str(p):hashlib.sha256((build/p).read_bytes()).hexdigest()
            for p in ('resident.lsrk','resident_abi/resident.rs','libresident.a','bindings.rs')}
