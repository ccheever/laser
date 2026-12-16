"""Harvest the real Drift bodies. K allocates, populates and edits the rows."""
from pathlib import Path
import json
import os
import shutil
import subprocess
from replay import literal
from acceptance import verify, wasm

folder = Path('oracle/flight')
test = ['test','client.lsrk','--pilot-fuel','100000000','--json']


def client(lines):
    yield (folder/'client.lsrk').read_text()
    for i, row in enumerate(lines):
        yield f'pub fn test_gc_integration_flight_{i}() -> bool:'
        if row.startswith('edge '):
            _,bits,at,seed,crossed,data=row.split()
            yield f'\treturn slice_edge(bits: {bits}, at: {at}, seed: {seed}, crossed: {crossed}, expected: {literal(bytes.fromhex(data))})'
            continue
        seed,ticks,n,stride,drifters,extra,clustered,fault,crossed,data=row.split()
        assert len(data)==50*int(n)
        yield f'\tvar rows: FixedArray[SliceMover, {n}]=fixed_new()'
        yield (f'\tlet crossings=slice_run(edit rows: rows.as_mut_slice(), seed: {seed}, ticks: {ticks}, '
               f'stride: {stride}, drifters: {drifters}, extra: {extra}, clustered: {clustered}, stream_fault: {fault})')
        yield f'\treturn crossings=={crossed} and slice_check(rows: rows.as_slice(), expected: {literal(bytes.fromhex(data))})'


def prepare(work,core,flags,prelude):
    d=work/'flight'
    d.mkdir(exist_ok=True)
    rust=(folder/'oracle.rs').resolve()
    subprocess.run([*flags,rust,'-o','capture'],cwd=d,check=True)
    raw=subprocess.check_output(['./capture'],cwd=d)
    (d/'vectors.tsv').write_bytes(raw)
    rows=raw.decode().splitlines()
    # Same address sequence remains stable. A shared stream advances instead.
    states=[line.split()[-1] for line in rows if not line.startswith('edge ')]
    assert states[0]==states[1] and states[2]!=states[3]
    (d/'client.lsrk').write_text('\n'.join(client(rows))+'\n')
    source='from "rows.lsrk" import SliceMover, SlicePoint\n'
    source+=prelude+(core/'world/boundary.lsrk').read_text()
    for name in ['types.lsrk','turn.lsrk']:
        path=Path('vendor/math')/name if name=='types.lsrk' else folder/'vendor'/name
        assert path.read_bytes()==(core.parent/'math'/name).read_bytes()
        source+=path.read_text()+'\n'
    (d/'prelude').write_text(source.replace('@export_abi\n','').replace('pub fn ','fn '))
    for name in ['rows.lsrk','step.lsrk']:
        shutil.copyfile(folder/name,d/name)
    (d/'engine.lsrk').write_text((d/'prelude').read_text()+(d/'step.lsrk').read_text())
    return d,rows


def run(work,core,flags,prelude,laser,pin):
    d,rows=prepare(work,core,flags,prelude)
    assert (d/'vectors.tsv').read_bytes()==(folder/'vectors.tsv').read_bytes()
    r=json.loads(subprocess.check_output([laser,*test],cwd=d))
    assert r['ok'] and r['test_report_version']==2 and r['passed']==len(rows)
    assert [(x['path'],x['status']) for x in r['entries']]==[('client.lsrk','complete')]
    evidence=dict(passed=r['passed'],edges=sum(row.startswith('edge ') for row in rows),
                  bodies=sum(int(row.split()[2]) for row in rows if not row.startswith('edge ')),
                  commands=['laser '+' '.join(test),'laser verify client.lsrk --lean --target=TARGET --json',
                            'laser build client.lsrk --lean --release --target=wasm32 -o client.wasm','node wasm.mjs client'],
                  lean=verify(d,laser,'client.lsrk'),wasm=wasm(d,laser,'client',r['passed']))
    from faults import sweep
    # Preserve the portable R4 comparison and separately require raw
    # bit parity on this host, including the generated NaN payloads.
    same='return a==b or ((a&2147483647)>2139095040 and (b&2147483647)>2139095040)'
    client_source=(d/'client.lsrk').read_text()
    assert client_source.count(same)==1
    (d/'exact.lsrk').write_text(client_source.replace(same,'return a==b'))
    exact_test=['test','exact.lsrk',*test[2:]]
    raw=json.loads(subprocess.check_output([laser,*exact_test],cwd=d))
    assert raw['ok'] and raw['test_report_version']==2 and raw['passed']==len(rows)
    assert [(x['path'],x['status']) for x in raw['entries']]==[('exact.lsrk','complete')]
    evidence['bitwise']=dict(passed=raw['passed'],wasm=wasm(d,laser,'exact',raw['passed']))
    evidence['commands'].extend(['laser '+' '.join(exact_test),
        'laser build exact.lsrk --lean --release --target=wasm32 -o exact.wasm','node wasm.mjs exact'])
    evidence['sweep']=sweep(d,folder,'step.lsrk',pin,test)
    return evidence
