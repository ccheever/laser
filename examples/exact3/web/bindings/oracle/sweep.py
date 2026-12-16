"""Bind reused mutation evidence to the compiler, inputs and test closure."""
import hashlib,json,os
from pathlib import Path

def digest():
    paths=[Path(p) for p in Path('order').read_text().splitlines()]
    paths.extend(Path('vendor').rglob('*.lsrk'))
    paths.extend(map(Path,['order','../types.lsrk','../active/walk.lsrk','../active/auth.lsrk']))
    paths.extend(Path('oracle',name) for name in (
        'mutant.py','assembly.py','faults.py','allocation.py','allocation.lsrk','private.lsrk',
        'boundaries.lsrk','observe_limits.lsrk','constant_limits.lsrk','wasm.mjs',
        'queries.json','vectors.json','target-pairs.json','audit.sh','audits/constants.tsv'))
    return dict(compiler_pin=os.environ['K_PIN'],sha256={
        str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(set(paths))})

def receipt():
    from assembly import assemble
    return dict(manifest=hashlib.sha256(Path('oracle/sweep.json').read_bytes()).hexdigest(),
                assembled=hashlib.sha256(assemble().encode()).hexdigest())

def verify():
    expected=json.loads(Path('oracle/sweep.json').read_bytes())
    current=digest()
    changed=sorted(k for k in current['sha256'].keys()|expected['sha256'].keys()
                   if expected['sha256'].get(k)!=current['sha256'].get(k))
    # auth contributes only web_active_index. Require identical emitted
    # K even if another function in that sibling changes after the sweep.
    proof=receipt()
    if proof!=json.loads(Path('oracle/sweep-assembly.json').read_bytes()):
        raise ValueError('constants sweep manifest or assembled K changed')
    if expected['compiler_pin']!=current['compiler_pin'] or set(changed)-{'../active/auth.lsrk'}:
        raise ValueError(f'constants sweep inputs changed: {changed}, check compiler pin')
    return proof['manifest']

if __name__=='__main__':
    import csv,sys
    if sys.argv[1:]==['--record']:
        src=Path(os.environ['CARGO_TARGET_DIR'])/'webbindings/audit/constants.tsv'
        with src.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==40
        lines=Path('constants.lsrk').read_text().splitlines()
        for row in rows:
            assert row['file']=='constants.lsrk'
            assert row['source']==lines[int(row['line'])-1].strip()
        Path('oracle/audits/constants.tsv').write_bytes(src.read_bytes())
        Path('oracle/sweep.json').write_text(json.dumps(digest(),indent=2)+'\n')
        Path('oracle/sweep-assembly.json').write_text(json.dumps(receipt(),indent=2)+'\n')
    print(verify())
