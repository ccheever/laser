from pathlib import Path
import csv,os,subprocess,hashlib,json
import job_sweep,last_sweep,sweep,owner_sweep

def inputs(data,tree,folder,run):
    snap=max(p for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())
    for path in [*Path('vendor/base').glob('*.lsrk'),Path('../vendor/base/text.lsrk'),
                 Path('../vendor/base/fields.lsrk'),Path('../vendor/base/number.lsrk')]:
        assert path.read_bytes()==(snap/path.name).read_bytes(),path
        print(path,'snapshot',snap.name,flush=True)
    for path in Path('../vendor/toml').glob('*.lsrk'):
        assert path.read_bytes()==(Path('../../base/toml')/path.name).read_bytes(),path
    data['snapshot']=snap.name
    assert data['laser'][:12] in (folder/'abi/defects.rs').read_text().splitlines()[0]
    run(['rustc','-O','oracle/escapes.rs','-o',folder/'escapes'])
    assert run([folder/'escapes'])==Path('escapes.lsrk').read_text()
    data['unicode']='rustc -O oracle/escapes.rs && ./escapes'
    cmd=['cargo','metadata','--offline','--locked','--no-deps','--format-version','1']
    metadata=json.loads(run(cmd,tree))
    data['metadata']=dict(command=' '.join(cmd),dependents=[
        p['name'] for p in metadata['packages'] if any(d['name']=='exact-loop' for d in p['dependencies'])])
    with Path('coverage.csv').open() as f: coverage=list(csv.DictReader(f))
    files={tree/'loop/src/defects.rs',*(tree/'loop/tests/defects_census').glob('*.rs')}
    assert {tree/r['rust_path'] for r in coverage}==files and len(files)==len(coverage)
    for r in coverage:
        assert len((tree/r['rust_path']).read_bytes().splitlines())==int(r['rust_lines'])
    data['files']={str(p.relative_to(tree)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)}
    data['k_sha256']=hashlib.sha256((folder/'defects.lsrk').read_bytes()).hexdigest()
    data['vectors']={p.name:dict(count=len(p.read_bytes().splitlines()),sha256=hashlib.sha256(p.read_bytes()).hexdigest()) for p in sorted(Path('oracle').glob('*.jsonl'))}

def mutations(data):
    reports={}
    prior=json.loads(Path('oracle/pre-owner.json').read_text())
    with Path('mutation-survivors.tsv').open() as f:
        allowed={(r['file'],r['line'],r['was'],r['became']):r['reason'] for r in csv.DictReader(f,delimiter='\t')}
    seen=set()
    for path in Path('order').read_text().splitlines():
        name=Path(path).stem
        if name=='escapes':continue # Regenerated exhaustively from rustc.
        if name=='owner': r=owner_sweep.check()
        elif name in ('plan','record','step'): r=job_sweep.check(name)
        elif name in ('invocation','decode'): r=last_sweep.check(name)
        else: r=sweep.check(path,True)
        if name in prior['mutations'] and r['hash']==prior['mutations'][name]['hash']:
            assert r==prior['mutations'][name]
            r['retained_from']=prior['laser']
        report=Path('oracle',name+'.tsv')
        r['report_sha256']=hashlib.sha256(report.read_bytes()).hexdigest()
        with report.open() as f:
            changes=[x for x in csv.DictReader(f,delimiter='\t') if x['result']=='SURVIVED']
        for x in changes:
            key=tuple(x[field] for field in ('file','line','was','became'))
            assert key in allowed and allowed[key],x
            seen.add(key)
            x['reason']=allowed[key]
        assert r['total']==r['refused']+len(changes)
        r['equivalent']=changes
        reports[name]=r
    assert seen==set(allowed)
    data['mutations']=reports
    data['rung2']=dict(three_arm=data['replay']['passed'],matched_generated=data['generated']['per_entry']*len(data['generated']['entries']),
                       refused=sum(r['refused'] for r in reports.values()),bypasses=len(data['bypasses']),corruptions=len(data['corruptions']),equivalent=len(seen))
    for name in ('stock','adapter'):
        data[name+'_summary']=dict(passed=sum(len(x['passed']) for x in data[name]),
                                  failed=[case for x in data[name] for case in x['failed']])
    data['rung3']=dict(claimed=False,reason='No real dependent in the pinned workspace. Stock census failure retained.')
