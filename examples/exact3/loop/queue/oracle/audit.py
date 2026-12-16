from check import *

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

def metadata(ev):
    info=json.loads(run(['cargo','metadata','--offline','--locked','--no-deps','--format-version','1'],tree))
    assert any(pkg['name']=='exact-loop' for pkg in info['packages'])
    ev['rung3']['dependents']=sorted(pkg['name'] for pkg in info['packages']
        if any(dep['name']=='exact-loop' for dep in pkg['dependencies']))
    ev['coverage']={str(i):dict(files=sum(r['rung']==str(i) for r in rows),
        lines=sum(int(r['rust_lines']) for r in rows if r['rung']==str(i))) for i in range(5)}
    ev['rung3']['vectors_equal_fresh_observation']={n:(work/'observe'/n).read_bytes()==(root/'oracle'/(n+'.jsonl')).read_bytes()
        for n in ['runs','gates']}

def extended(ev):
    import suite, sweep, fuzz
    from fixtures import observed
    dest=work/'build'
    diff=ev['rung2']
    diff['wasm_vectors']=int(run(['node','oracle/wasm.js',dest/'queue.wasm']))
    assert diff['wasm_vectors']==diff['vectors']
    diff['fixture_projections'],diff['gate_projections']=observed()[1:]
    diff['manifest_and_git_cases'],diff['payload_cases']=fuzz.generated()
    assert diff['manifest_and_git_cases']>=1_000_000
    ev['vendor']=verify_vendor()
    if 'quick' in args: return
    diff['mutations']=sweep.check()
    diff['sweep']='python3 -B oracle/sweep.py'
    import graph
    ev['joined']=graph.graph()
    ev['rung3']=suite.audit()
    ev['rung3']['concurrent_union']='queue_return_controls::concurrent_union'
    commands.append('adapter test binary --exact queue_return_controls::concurrent_union')
    import returns
    ev['rung3']['replacement']=returns.audit(work,tree)
    commands.append('per entry: adapter test binary --exact queue_return_controls::ENTRY with publication marker and Rust replacement')
    import joint
    ev['rung3']['combined_library']=joint.joint()
    ev['rung3']['combined_receipts']=joint.receipts()
    metadata(ev)
    ev['definition']='passed means all differential checks passed and the observed and adapted failure sets equal stock'
    ev['rung3']['all_originals_passed']=all(not t['failed'] for t in ev['rung3']['adapter'].values())
    ev['rung3']['status']='blocked'
    ev['rung2']['sweep_hashes']=['oracle/sweep/hashes.json','oracle/sweep/payload.lsrk.json']
    ev['rung3']['disabled_count']=len(ev['rung3']['disabled'])
    ev['rung3']['replacement_count']=len(ev['rung3']['replacement']['refused'])
    ev['rung2']['equivalent']='mutation-survivors.tsv'
    ev['passed']=ev['rung3']['stock']==ev['rung3']['adapter']
