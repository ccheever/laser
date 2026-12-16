"""Bind reused mutation evidence to the compiler, inputs and test closure."""
import hashlib,json,os
from pathlib import Path

def digest():
    paths=[Path(p) for p in Path('order').read_text().splitlines()]
    paths.extend(Path('vendor').rglob('*.lsrk'))
    paths.extend(map(Path,['order','../types.lsrk','../shared/file_map.lsrk','../shared/style_parts.lsrk','../active/walk.lsrk','../active/auth.lsrk']))
    paths.extend(Path('oracle',name) for name in (
        'mutant.py','assembly.py','faults.py','allocation.py','allocation.lsrk','private.lsrk',
        'boundaries.lsrk','observe_limits.lsrk','constant_limits.lsrk','wasm.mjs',
        'queries.json','vectors.json','target-pairs.json','audit.sh','audits/constants.tsv',
        'style-cases.json','audits/parts.tsv','sweep.json','sweep-assembly.json'))
    return dict(compiler_pin=os.environ['K_PIN'],sha256={
        str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(set(paths))})

def receipt():
    from assembly import assemble
    return dict(manifest=hashlib.sha256(Path('oracle/parts-sweep.json').read_bytes()).hexdigest(),
                assembled=hashlib.sha256(assemble().encode()).hexdigest())

def verify():
    expected=json.loads(Path('oracle/parts-sweep.json').read_bytes())
    current=digest()
    changed=sorted(k for k in current['sha256'].keys()|expected['sha256'].keys()
                   if expected['sha256'].get(k)!=current['sha256'].get(k))
    # auth contributes only web_active_index. Require identical emitted
    # K even if another function in that sibling changes after the sweep.
    proof=receipt()
    if proof!=json.loads(Path('oracle/parts-sweep-assembly.json').read_bytes()):
        raise ValueError('parts sweep manifest or assembled K changed')
    if expected['compiler_pin']!=current['compiler_pin'] or set(changed)-{'../active/auth.lsrk'}:
        raise ValueError(f'parts sweep inputs changed: {changed}, check compiler pin')
    # The retained constants sweep predates the Parts seam. Check every
    # unchanged input against that receipt too, including its original TSV.
    old=Path('oracle/sweep.json')
    historical=json.loads(old.read_bytes())
    pin=json.loads(Path('oracle/sweep-assembly.json').read_bytes())
    assert hashlib.sha256(old.read_bytes()).hexdigest()==pin['manifest']
    assert historical['compiler_pin']==current['compiler_pin']
    replaced={'parts.lsrk','oracle/assembly.py','oracle/mutant.py','oracle/audit.sh',
              'oracle/wasm.mjs','../active/auth.lsrk'}
    for path,value in historical['sha256'].items():
        if path not in replaced: assert current['sha256'][path]==value,path
    return proof['manifest']

if __name__=='__main__':
    import csv,sys
    if sys.argv[1:]==['--record']:
        src=Path(os.environ['CARGO_TARGET_DIR'])/'webbindings/audit/parts.tsv'
        with src.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==40
        lines=Path('parts.lsrk').read_text().splitlines()
        for row in rows:
            assert row['file']=='parts.lsrk'
            assert row['source']==lines[int(row['line'])-1].strip()
        Path('oracle/audits/parts.tsv').write_bytes(src.read_bytes())
        Path('oracle/parts-sweep.json').write_text(json.dumps(digest(),indent=2)+'\n')
        Path('oracle/parts-sweep-assembly.json').write_text(json.dumps(receipt(),indent=2)+'\n')
    print(verify())
