"""Reference transaction with both unchanged sibling bodies."""
from pathlib import Path
import os,shutil,gzip,json

vectors=Path("oracle/wire.json.gz")

def generated(work,item,run,count=1000000,refresh=False):
    root=Path(os.environ['RUST_TREE'])/'web/src'
    draw=(root/'drawing.rs').read_text()
    transport=(root/'route_requests.rs').read_text()
    markers=(root/'mutation_host.rs').read_text()
    a=transport.index('#[derive(Clone, Copy, Default)]\npub(crate) struct Transport')
    b=transport.index('pub(crate) fn startup_activation',a)
    b=transport.rindex(');',a,b)+2
    code='mod events {\n'+item('events','replace_once')+'}\n'
    code+='mod drawing {\n'+draw[draw.index('const TURN_HOOKS'):draw.index('const END_HOOK')]+draw[draw.index('const END_HOOK'):draw.index(';',draw.index('const END_HOOK'))+1]+item('drawing','turn')+'}\n'
    code+='mod routes {\n'+item('routes','select_template')+'pub mod requests {use crate::active;\n'
    code+=transport[a:b]+'\n'+''.join(item('route_requests',name) for name in ['startup_carrier','wire_transport','transport_with_headers'])+'}\n}\n'
    code+='mod host {use crate::Checked;\n'+next(line for line in markers.splitlines() if 'const DELIVERY_MARKERS:' in line)+'\n'+item('mutation_host','transaction_with_requests')+'}\n'
    (work/'wire-reference.rs').write_text(code)
    for file in ['app-mutation.js','request-transport.js']:shutil.copy(root/file,work)
    shutil.copy('oracle/wire.rs',work)
    os.environ['BINDINGS']=str(work/'webmutation.rs')
    run('rustc','--edition=2021','-O',work/'wire.rs','-L',work,'-lstatic=webmutation','-o',work/'wire')
    lines=run(work/'wire',str(count)).splitlines()
    a,b=map(int,lines.pop().split())
    if refresh:vectors.write_bytes(gzip.compress(json.dumps(lines).encode(),mtime=0))
    assert lines==json.loads(gzip.decompress(vectors.read_bytes()))
    assert a+b==count and a and b
    return dict(accepted=a,refused=b,vectors=len(lines))

def tests(lit):
    cases=[]
    for i,line in enumerate(json.loads(gzip.decompress(vectors.read_bytes()))):
        mode,local,flags,source,script,tag,answer=line.split('\t')
        a,b,w=[bytes.fromhex(field).decode() for field in [source,script,answer]]
        body=[f'pub fn test_web_mutation_transport_{i}() -> bool:', 'facets fuel',
            'var d: FixedArray[u8, 32768]=fixed_new()',
            'var t: FixedArray[u8, 32768]=fixed_new()',
            'var dst: FixedArray[u8, 32768]=fixed_new()',
            f'let n=web_mutation_wire(source: {lit(a)}, script: {lit(b)}, mode: {mode}, local: {local}, flags: {flags}, edit drawn: d.as_mut_slice(), edit wired: t.as_mut_slice(), edit dst: dst.as_mut_slice())']
        if tag=='Ok':body.append('let m=n')
        else:
            body+=['if n>=0: return false','var m: i64=0','if n<= -100: m= -100-n',
                   'else: m=web_mutation_error(code: n, edit dst: dst.as_mut_slice())']
        body.append(f'return m=={len(w.encode())} and dst.as_slice().eq_at(0,{lit(w)})')
        cases.append('\n\t'.join(body)+'\n')
    return '\n'.join(cases)
