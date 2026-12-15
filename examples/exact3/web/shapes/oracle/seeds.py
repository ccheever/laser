"""Make a successful early return in each dispatch and check the mismatch."""
from pathlib import Path
import os

def mutants(work,run,src,counts):
    refused=[]
    source=src.read_text()
    for op in sorted(counts,key=int):
        line=next(x for x in source.splitlines() if x.startswith(f'\tif op=={op}: return web_'))
        fault=work/'fault.lsrk'
        # The compiler specializes the byte comparator at its concrete call.
        # Insert before dispatch so this call remains type-checked.
        fault.write_text(source.replace(line, f'\tif op=={op}: return 0\n'+line,1))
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
            bridge=bridge.replace('let bytes = fields.iter()', 'return String::new(); let bytes = fields.iter()',1)
        (work/'bridge.rs').write_text(bridge)
        run('rustc','--edition=2021',work/'calls.rs','--cfg','bridge_fault' if fault else 'bridge_checks','-L',work,'-lstatic=shapes','-o',work/'calls',
            env=dict(os.environ,BINDINGS=str(work/'shapes.rs')))
        total,wrong=map(int,run(work/'calls',reject=fault).split())
        assert total and wrong==(total if fault else 0)
    return wrong

def review_faults(work,run,src):
    """Each independently reported factory edit must reach an output mismatch."""
    tests=[('m07',21,'if n>end: end=n','if n>end: end=arity'),
           ('m09',24,'for i in 6..<a.len:','for i in 7..<a.len:'),
           ('m17',20,'for i in 3..<a.len:','for i in 4..<a.len:')]
    body=Path('factories.lsrk').read_text()
    unit=src.read_text()
    assert unit.count(body)==1
    refused=[]
    for name,op,old,new in tests:
        assert body.count(old)==1,old
        fault=work/(name+'.lsrk')
        fault.write_text(unit.replace(body,body.replace(old,new)))
        wasm=fault.with_suffix('.wasm')
        run(os.environ['LASER'],'build',fault,'--release','--lean','--target=wasm32','-o',wasm)
        output=run('node','oracle/wasm.mjs',wasm,reject=True)
        assert 'AssertionError' in output and f'operation {op}' in output,output[-700:]
        print(name,'rejected at',op,flush=True)
        refused.append(name)
    return refused
