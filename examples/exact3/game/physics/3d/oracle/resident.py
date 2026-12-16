"""Compile the private native owner from the same portable tree definitions."""
from pathlib import Path
import re,hashlib

def source(production,entry="owner"):
    owner=Path('broad',entry+'.lsrk').read_text()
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

def check_heap():
    from check import run,build
    emitted=(build/'resident_abi/resident.c').read_text()
    owner=re.search(r'(laser_host_\w+_P3ResidentTree_\w+)_create\(',emitted)[1]
    probe=Path('broad/oracle/heap.c').read_text()
    for name in ('State','size','begin','create','destroy'):
        probe=re.sub(r'\b'+name.upper()+r'\b',owner+'_'+name,probe)
    for name in ('allocations','copy_row','change','begin_list','batch'):
        method=re.findall(r'uint64_t ('+owner+r'_method\d+)\([^{}]*\{[^{}]*_call_'+name+r'\(',emitted)
        assert len(method)==1,name
        probe=re.sub(r'\b'+name.upper()+r'\b',method[0],probe)
    (build/'heap.c').write_text(probe)
    run('clang','-std=c11','-O1','-ffp-contract=off','heap.c','-lm','-o','heap')
    measured=int(run('./heap'))
    assert measured==4097*3+4
    return measured

def compile_owner(production,name="broad"):
    from check import run,build,laser
    text=source(production)
    (build/'resident.lsrk').write_text(text)
    run(laser,'build','resident.lsrk','--owner','P3ResidentTree','--release','--lean','--emit-abi','resident_abi','--static-lib','libresident.a')
    (build/'families.lsrk').write_text(source(production,'families'))
    run(laser,'build','families.lsrk','--owner','P3ResidentFamilies','--release','--lean','--emit-abi','families_abi','--static-lib','libfamilies.a')
    (build/'bindings.rs').write_text('include!("abi/'+name+'.rs");\npub mod resident {include!("resident_abi/resident.rs");}\npub mod families {include!("families_abi/families.rs");}\n')
    from check import evidence
    evidence['heap_observations']=check_heap()
    return {str(p):hashlib.sha256((build/p).read_bytes()).hexdigest()
            for p in ('resident.lsrk','resident_abi/resident.rs','libresident.a','families.lsrk','families_abi/families.rs','libfamilies.a','bindings.rs')}
