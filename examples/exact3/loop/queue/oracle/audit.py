from check import *
import re

def verify_vendor():
    latest=sorted(p for p in Path('../../base/snapshot').iterdir() if p.is_dir())[-1]
    matches={}
    for p in sorted(Path('vendor').rglob('*.lsrk')):
        ref=latest/p.name if p.parent.name=='base' else latest/'toml'/p.name
        if not ref.exists(): ref=Path('../../base/toml')/p.name
        assert p.read_bytes()==ref.read_bytes(),p
        matches[p.name]=str(ref)
    print('Base snapshot',latest.name)
    run(['rustc','-O',root/'oracle/escapes.rs','-o','escapes'],work)
    assert run(['./escapes'],work) in Path('text_ops.lsrk').read_text()
    return matches

def extended(ev):
    import suite, sweep, fuzz
    from fixtures import observed
    dest=work/'build'
    diff=ev['rung2']
    diff['wasm_vectors']=int(run(['node','oracle/wasm.js',dest/'queue.wasm']))
    assert diff['wasm_vectors']==diff['vectors']
    diff['fixture_projections'],diff['gate_projections']=observed()[1:]
    diff['manifest_and_git_cases']=fuzz.generated()
    assert diff['manifest_and_git_cases']>=1_000_000
    ev['vendor']=verify_vendor()
    if 'quick' in args: return
    diff['mutations']=sweep.check()
    diff['sweep']='python3 -B oracle/sweep.py'
    import graph
    ev['joined']=graph.graph()
    ev['rung3']=suite.audit()
    ev['definition']='passed means all differential checks passed and the observed and adapted failure sets equal stock'
    ev['rung3']['all_originals_passed']=all(not t['failed'] for t in ev['rung3']['adapter'].values())
    ev['rung3']['status']='blocked'
    ev['rung2']['sweep_hashes']='oracle/sweep/hashes.json'
    ev['rung2']['equivalent']='mutation-survivors.tsv'
    ev['passed']=ev['rung3']['stock']==ev['rung3']['adapter']
