import os, shutil
from pathlib import Path as P

def harvest(work,run,mode):
    src=(P(os.environ['RUST_TREE'])/'web/src/resource.rs').read_text()
    m=src[src.index('match (region.kind, arms.as_slice())'):src.index('        };\n        if region.kind == RegionKind::Each')]
    (work/'match.rs').write_text(m)
    shutil.copy('oracle/regions.rs',work)
    run('rustc','--edition=2021',work/'regions.rs','-o',work/'regions')
    data=run(work/'regions')
    path=P('oracle/regions.tsv')
    if mode=='harvest': path.write_text(data)
    assert path.read_text()==data

def cases(lit):
    for i,line in enumerate(P('oracle/regions.tsv').read_text().splitlines()):
        kind,n,flags,value=line.split('\t')
        args=[b'subject',b'[A]',b'[B]',b'v1',b'[v1,x1]' if int(flags)&2 else b'v1',b'item{3}',b'13']
        blob=b''.join(len(a).to_bytes(4,'little')+a for a in args)
        call=f'web_resource_region(kind: {kind}, count: {n}, flags: {flags}, args: {lit(blob)}, edit dst: buf.as_mut_slice())'
        result='-4' if value.startswith('!') else str(len(value))+f' and buf.as_slice().eq_at(0,{lit(value.encode())})'
        yield f'''pub fn test_web_resources_region_{i}() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8,256]=fixed_new()
\treturn {call}=={result}
'''
