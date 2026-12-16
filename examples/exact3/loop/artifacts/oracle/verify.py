"""Evidence boundaries shared between clean checks and local incremental runs."""
import csv, hashlib, json, os, re, subprocess
from pathlib import Path

def sources(tree):
    snapshot=max(p.name for p in Path('../../base/snapshot').iterdir() if p.is_dir() and p.name.isdigit())
    for f in Path('vendor/base').glob('*.lsrk'):
        assert (Path('../../base/snapshot')/snapshot/f.name).read_bytes()==f.read_bytes(),f
    print('base snapshot',snapshot,flush=True)
    for f in Path('vendor/process').glob('*.lsrk'):
        assert (Path('../process')/f.name).read_bytes()==f.read_bytes(),f
    for f in Path('vendor/shared').glob('*.lsrk'):
        original=Path('..')/f.name if f.name=='types.lsrk' else Path('../shared')/f.name
        assert original.read_bytes()==f.read_bytes(),f
    with open('coverage.csv') as stream:
        rows=list(csv.DictReader(stream))
    assert len(rows)==len({r['rust_path'] for r in rows})==8
    assert all(len((tree/r['rust_path']).read_bytes().splitlines())==int(r['rust_lines']) for r in rows)
    return snapshot

def dependent_count(tree,run):
    args=['cargo','metadata','--offline','--locked','--no-deps','--format-version','1']
    packages=json.loads(next(s for s in run(args,tree).splitlines() if s.startswith('{')))['packages']
    return [p['name'] for p in packages if any(d['name']=='exact-loop' for d in p['dependencies'])]

def protocol(work,module,run,laser,lit):
    cases=Path('oracle/protocol.lsrk').read_text()
    for i,(file,kind,debug) in enumerate([('wrapper',1,'false'),('wrapper-debug',1,'true'),('private',0,'false'),('simulator',2,'false')]):
        expected=Path('oracle',file+'.txt').read_text()
        actual="/a path:/other's bin" if kind==2 else '/actual/cargo'
        cases+=f"""
fn test_lo_artifacts_script_{i}() -> bool:
	var dst: FixedArray[u8,{len(expected)}]=fixed_new()
	let n=lo_artifacts_script(mode: {kind},root: b"/root's checkout",dir: b"/cache/child's guard",real: {lit(actual)},declared: {debug},debug: {debug},edit dst: dst.as_mut_slice())
	return n=={len(expected)} and dst.as_slice().eq_at(0,{lit(expected)})
"""
    (work/'protocol.lsrk').write_text(module.read_text()+'\n'+cases)
    report=json.loads(run([laser,'test','protocol.lsrk','--json']))
    assert report['ok'] and report['passed']==cases.count('fn test_lo_artifacts_')
    assert report['entry_errors']==0 and [e['status'] for e in report['entries']]==['complete']
    assert len(report['arms'])==3
    return [t['name'] for t in report['entries'][0]['tests']]

def summary(log):
    content=log.read_text()
    rows=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',content,re.M))
    assert len(rows)==51 and 'test result:' in content,content[-1200:]
    return dict(passed=list(rows.values()).count('ok'),failed=[k for k,v in rows.items() if v=='FAILED'])

def keep_failure(path,name):
    text=path.read_text()
    if 'failures:\n' in text:
        failure=text[text.index('failures:\n'):]
        for key in ['CARGO_TARGET_DIR','LANE_ROOT','RUST_TREE']:
            if os.environ.get(key):
                failure=failure.replace(os.environ[key],'$'+key)
        Path('oracle',name+'-failures.log').write_text(failure)

def cached_sweep(folder):
    # Historical eight-site sweep. Bind the exact original join, driver,
    # tests, compiler, dependencies and raw TSVs. New modules are swept
    # independently and never counted as part of this run.
    saved=json.loads((folder/'original.json').read_text())
    expected=saved['signature']
    assert expected==(folder/'fingerprint').read_text().strip()
    files=[Path(k) for k in (folder/'order').read_text().splitlines()]
    assert [f for f in Path('order').read_text().splitlines() if Path(f) in files]==list(map(str,files))
    h=hashlib.sha256((saved['compiler']+'\n').encode())
    for p in files+sorted(Path('oracle').glob('*.txt'))+sorted(Path('vendor').rglob('*.lsrk'))+list(map(Path,['order','oracle/stage.py','oracle/vectors.jsonl','oracle/quick.py','oracle/wasm.js','oracle/regression.js','oracle/sweep.py','oracle/protocol.lsrk','oracle/mutations.py'])):
        if p==Path('vendor/shared/unit_catalog.lsrk'):
            # First imported by catalog.lsrk, outside this exact join.
            assert all('unit_catalog.lsrk' not in f.read_text() for f in files)
            continue
        content=folder/'order' if p==Path('order') else p
        h.update(str(p).encode()+b'\0'+hashlib.sha256(content.read_bytes()).digest())
    assert h.hexdigest()==expected,'stale historical sweep'
    stats={}
    for f in files:
        name=f.stem+'.tsv'
        assert hashlib.sha256((folder/name).read_bytes()).hexdigest()==saved['sources'][name]
        with (folder/(f.stem+'.tsv')).open() as stream:
            rows=list(csv.DictReader(stream,delimiter='\t'))
        assert len(rows)==8 and all(r['file']==str(f) for r in rows)
        stats[f.name]=dict(seeded=len(rows),refused=sum(r['result']=='refused' for r in rows),
                           survivors=[r['line'] for r in rows if r['result']!='refused'])
    return dict(compiler=saved['compiler'],followup=saved['followup'],signature=expected,command="kmutate FILE --root . --max 8 --jobs 1 --run 'python3 -B oracle/quick.py'",files=stats)

def signature(tree):
    from quick import fingerprint
    h=hashlib.sha256(fingerprint().encode())
    paths=list(Path('oracle/adapter').glob('*.*'))+list(Path('oracle').glob('*.rs'))+list(Path('oracle').glob('*.jsonl'))
    paths+=[p for p in Path('oracle').iterdir() if p.suffix in {'.py','.js','.lsrk'}]
    for p in sorted(paths):
        h.update(p.read_bytes())
    with open('coverage.csv') as stream:
        for row in csv.DictReader(stream):
            h.update((tree/row['rust_path']).read_bytes())
    return h.hexdigest()

def compare(work,tree,e,overlay):
    from adapter.install import install
    from suite import command
    # Compare a newly installed tree to the one that ran, down to its bindings.
    root=overlay()
    install(root,work)
    for path in ['build.rs','src/hourly/art_abi.rs','src/hourly/artifacts.rs',
                 'src/hourly/artifacts/evidence.rs','src/hourly/artifacts/workspaces.rs']:
        assert (root/'loop'/path).read_bytes()==(work/'integrated/loop'/path).read_bytes(),path
    with open('coverage.csv') as stream:
        for row in csv.DictReader(stream):
            path=row['rust_path']
            assert (tree/path).read_bytes()==(work/'indexed'/path).read_bytes()
            if row['kind']=='test':
                assert (tree/path).read_bytes()==(work/'integrated'/path).read_bytes()
    for kind in ['stock','adapted']:
        log=work/(kind+'.log')
        e['rung3'][kind]=summary(log)
        keep_failure(log,kind)
    calls={}
    for item in (work/'reached.tsv').read_text().splitlines():
        case,entry=item.split('\t')
        calls.setdefault(case,set()).add(entry)
    cases=re.findall(r'^test (\S+) \.\.\. (?:ok|FAILED)$',(work/'adapted.log').read_text(),re.M)
    seen={k:sorted(calls[k]) for k in cases if k in calls}
    assert seen
    from_selection=next(k for k in cases if k.endswith('::fixed_lookup_in_another_package_selects_the_hourly_audit'))
    assert 'lo_artifacts_candidates' in seen.get(from_selection,[]),from_selection
    e['rung3']['reached']=seen
    e['rung3']['no_named_call']=[k for k in cases if k not in seen]
    e['rung3']['command']=' '.join(command())
    regressions=set(e['rung3']['adapted']['failed'])-set(e['rung3']['stock']['failed'])
    e['rung3']['regressions']=sorted(regressions)
    e['passed']=not regressions
    Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
    assert not regressions,regressions
