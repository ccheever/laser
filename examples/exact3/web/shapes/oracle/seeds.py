"""Make a successful early return in each dispatch and check the mismatch."""
from pathlib import Path
import os

def mutants(work,run,src,counts):
    refused=[]
    source=src.read_text()
    for op in sorted(counts,key=int):
        line=next(x for x in source.splitlines() if x.startswith(f'\tif op=={op}: return web_'))
        fault=work/'fault.lsrk'
        fault.write_text(source.replace(line, f'\tif op=={op}: return 0',1))
        run(os.environ['LASER'],'build',fault,'--release','--lean','--target=wasm32','-o',work/'fault.wasm')
        result=run('node','oracle/wasm.mjs',work/'fault.wasm',reject=True)
        assert 'AssertionError' in result, result[-600:]
        refused.append(int(op))
    return refused

def bypass(work,run):
    for file in ['calls.rs','decode.rs','vectors.tsv']:
        path=Path('oracle/adapter' if file.endswith('rs') else 'oracle')/file
        (work/file).write_text(path.read_text())
    for fault in [False,True]:
        bridge=Path('oracle/adapter/bridge.rs').read_text()
        if fault:
            bridge=bridge.replace('let mut ends =','return String::new(); let mut ends =',1)
        (work/'bridge.rs').write_text(bridge)
        run('rustc','--edition=2021',work/'calls.rs','-L',work,'-lstatic=shapes','-o',work/'calls',
            env=dict(os.environ,BINDINGS=str(work/'shapes.rs')))
        total,wrong=map(int,run(work/'calls',reject=fault).split())
        assert total and wrong==(total if fault else 0)
    return wrong
