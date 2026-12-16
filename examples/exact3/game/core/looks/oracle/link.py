"""Generate native owner methods from the group's K signatures."""
from pathlib import Path
import os, re, subprocess, sys
here=Path(__file__).resolve().parent
group=here.parent
core=group.parent
sys.path.insert(0,str(core/'oracle'))
from base import projection_provider
from shared import internal

def provider():
    return internal(core/'shared/projection.lsrk')+'\n'

def dependencies():
    return projection_provider.source(core).replace('pub ', '')+'\n'+provider()

def owner(body):
    bindings=['owner GcLooksProjection:',
              '\troots: Arena[GcProjection]=arena_new(0)',
              '\tcells: Arena[GcProjectionCell]=arena_new(0)',
              '\twork: Arena[GcProjectionCell]=arena_new(0)']
    for name,args,ret in re.findall(r'^fn gc_looks_link_(\w+)\((.+)\) -> (\w+):',body,re.M):
        pos=args.rindex('Arena[')
        end=args.index(']',pos)+1
        loans=re.findall(r'\b(roots|cells|work)\b',args[:end])
        params=args[end:].removeprefix(', ')
        actual=['edit '+arg+':' for arg in loans]
        edit=''
        for param in params.split(', ') if params else []:
            if param.startswith('edit '): edit='edit '
            actual.append(edit+param.split(':')[0].removeprefix('edit ')+':')
            if ':' in param: edit=''
        bindings.extend([f'\tfn {name}({params}) -> {ret}:','\t\tfacets no_gc',
                         f'\t\treturn gc_looks_link_{name}('+', '.join(actual)+')'])
    return '\n'.join(bindings)+'\n'

def build(work):
    out=work/'projection'
    out.mkdir(exist_ok=True)
    (out/'projection_ops.lsrk').write_text(projection_provider.source(core))
    body=(group/'link.lsrk').read_text()
    (out/'session.lsrk').write_text(dependencies()+body+'\n'+owner(body))
    subprocess.run([os.environ['LASER'],'build','session.lsrk','--owner','GcLooksProjection',
        '--lean','--release','--emit-abi','abi','--static-lib',work/'libprojection.a'],cwd=out,check=True)
    return out/'abi/session.rs'

if __name__=='__main__': build(Path(sys.argv[1]).resolve())
