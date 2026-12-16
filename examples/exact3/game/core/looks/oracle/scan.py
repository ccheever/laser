"""Re-use a checked replay directory for the independent kmutate pass."""
import csv, hashlib, json, os, re, subprocess, sys
from pathlib import Path
import fixtures
group=Path(__file__).resolve().parent.parent
work=Path(sys.argv[1]).resolve()
lib=(work/'replay_lib.lsrk' if (work/'replay_lib.lsrk').exists() else work/'looks.lsrk').read_text()
raw=(work/'testlooks.lsrk').read_text()
assert raw.startswith(lib) and (work/'vectors.txt').read_bytes()==(group/'oracle/vectors.txt').read_bytes()
tests=raw[len(lib):]
cases='\n'.join(fixtures.cases((group/'oracle/messages.txt').read_text(),(group/'oracle/private.txt').read_text()))
extra=(group/'oracle/fixtures.lsrk').read_text()+'\n'+cases+'\n'
modules={
    'segmented':'segmented','catalog':'catalog',
    'link':'link', 'projection':'projection', 'codec':'codec', 'dispatch':'dispatch', 'scalar':'scalar', 'lifecycle':'lifecycle', 'declaration':'declaration',
    'restarts':'observer summary', 'name_work':'names', 'limit':'limit', 'tracks':'track',
    'decisions':'ordinal', 'log_window':'serial', 'directory':'names', 'spare_index':'spare',
    'rows':'hints proof abort retirement', 'transaction':'hints proof abort retirement',
    'proof':'proof abort retirement', 'publish':'projection',
}
def join(file):
    if file=='catalog':
        import scalar
        from base import pubshape_provider
        ops=pubshape_provider.source(group.parent).split('\n',1)[1]
        parts=[scalar.internal(group.parent/'shared/records.lsrk'),scalar.internal(group.parent/'shared/shapes.lsrk'),(group.parent/'vendor/game/data/text.lsrk').read_text(),ops,
               scalar.internal(group.parent/'shared/pubshape.lsrk'),(group/'oracle/edges_catalog.lsrk').read_text()]
        return '\n'.join(parts)
    if file=='segmented':
        import scalar
        return scalar.internal(group.parent/'shared/pieces.lsrk')+'\n'+(group/'oracle/edges_segmented.lsrk').read_text()
    if file=='projection':
        import link
        return link.dependencies()+(group/'link.lsrk').read_text()+'\n'+(group/'oracle/edges_projection.lsrk').read_text()
    if file=='link':
        import link
        return link.dependencies()+(group/'oracle/edges_link.lsrk').read_text()
    if file=='codec':
        import scalar
        return scalar.codec(isolated=True)+(group/'oracle/edges_codec.lsrk').read_text()
    if file=='dispatch':
        import scalar
        from base import track_provider
        # The mix operation is already in the file under test.
        ops=track_provider.source(group.parent).split('pub fn gc_looks_mix(')[0]
        track='\n'.join(l for l in ops.splitlines() if not l.startswith('from '))+'\n'
        track+=scalar.internal(group.parent/'shared/track.lsrk')+'\n'
        track+=(group.parent/'motion/sampling.lsrk').read_text()+'\n'
        return scalar.providers()+scalar.dispatch()+track+(group/'oracle/edges_dispatch.lsrk').read_text()
    if file=='scalar':
        import scalar
        return scalar.providers()+scalar.index()+scalar.replay()
    base=(group.parent/'types.lsrk').read_text()+(group.parent/'vendor/game/data/text.lsrk').read_text()
    if file in ('lifecycle','declaration'): return (group/'oracle'/('edges_'+file+'.lsrk')).read_text()
    if file=='spare_index':
        import spare
        base='\n'.join(spare.replay((group/'oracle/spare.txt').read_text()))+'\n'
    if file=='directory':
        base+=(group/'name_work.lsrk').read_text()+(group/'oracle/name_tests.lsrk').read_text().split('pub fn test_')[0]
    if file=='log_window': base+=(group/'decisions.lsrk').read_text()
    if file=='tracks': base+=(group.parent/'motion/sampling.lsrk').read_text()
    if file in ('rows','transaction','proof'):
        for other in ['decisions','rows','transaction','proof']:
            if file!=other: base+=(group/(other+'.lsrk')).read_text()
        base+=(group/'oracle/row_tests.lsrk').read_text()+(group/'oracle/proof_tests.lsrk').read_text().split('pub fn test_gc_looks_proof')[0]
        base+='fn gc_looks_test_retirement'+(group/'oracle/proof_tests.lsrk').read_text().split('fn gc_looks_test_retirement')[1].split('pub fn test_gc_looks_abort')[0]
        base+=(group/'oracle/retirement.lsrk').read_text()+extra.split('// A no-decoder')[0]+extra[extra.index('fn gc_looks_fixture_edit'):].split('pub fn test_gc_looks_mismatch')[0]
    if file=='publish':
        for other in ['name_work','limit','decisions','rows']:
            base+=(group/(other+'.lsrk')).read_text()
        base+=re.search(r'^const GC_LOOKS_HUD: .*$',tests,re.M)[0]+'\n'
        base+=extra[extra.index('// A no-decoder'):extra.index('fn gc_looks_fixture_edit')]+extra[extra.index('pub fn test_gc_looks_mismatch'):]
    if file=='name_work': base+=(group/'oracle/name_tests.lsrk').read_text().split('pub fn test_')[0]
    if file=='restarts': base=(group/'oracle/summary_tests.lsrk').read_text()
    for part in re.split(r'(?=^pub fn test_gc_looks_)',tests,flags=re.M):
        if any(part.startswith('pub fn test_gc_looks_'+p) for p in modules[file].split()):
            base+=re.split(r'\n(?=\S)',part)[0]+'\n'
    boundary=group/'oracle'/('edges_'+file+'.lsrk')
    if boundary.exists(): base+=boundary.read_text()
    return base
with (group/'mutation-survivors.tsv').open() as f:
    equivalents=list(csv.DictReader(f,delimiter='\t'))
unexpected=[]
report_only=sys.argv[2:]==['--report']
assert set(modules)=={Path(name).stem for name in (group/'join').read_text().splitlines()}
for file in ([] if report_only else sys.argv[2:] or modules):
    root=work/('scan-'+file)
    root.mkdir(exist_ok=True)
    name=file+'.lsrk'
    (root/'compiler-pin').write_text(os.environ.get('K_PIN') or os.environ['LASER_PIN'])
    (root/name).write_bytes((group/name).read_bytes())
    (root/'check.txt').write_text(join(file))
    command='cat '+name+' check.txt > run.lsrk && "$LASER" test run.lsrk'
    if os.getenv('K_CHECK_ENV'): command='. "$K_CHECK_ENV" && '+command
    print('scanning',file,flush=True)
    (work/(file+'.tsv')).unlink(missing_ok=True)
    p=subprocess.run(['kmutate',name,'--root','.','--seed','1','--max','40', '--out',str(work/(file+'.tsv')),'--run',command],
         cwd=root,env=dict(os.environ,TMPDIR=str(work)))
    with (work/(file+'.tsv')).open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert p.returncode in (0,1) and len(rows)==40
    for row in rows:
        if row['result']=='refused': continue
        if row['result']=='SURVIVED' and any(all(row[k]==item[k] for k in ('file','line','was','became'))
                                             for item in equivalents): continue
        unexpected.append(row)
if unexpected: raise SystemExit(f'Unresolved mutations: {unexpected}')

# Allow parallel per-file runs to be collected only if they used exactly
# the current source, dependencies, tests and vectors. Exclude durations.
if report_only or not sys.argv[2:]:
    def digest(data):
        return hashlib.sha256(data).hexdigest()
    prior=json.loads((group/'mutation-scan.json').read_text()) if report_only else {}
    files={}
    for file in sorted(modules):
        name=file+'.lsrk'
        root=work/('scan-'+file)
        if report_only and not root.exists():
            old=prior['files'][name]
            assert prior['seed']==1 and prior['vectors_sha256']==digest((work/'vectors.txt').read_bytes())
            assert old['source_sha256']==digest((group/name).read_bytes()),name
            assert old['tests_sha256']==digest(join(file).encode()),name
            assert old['compiler_pin'] and old['seeded']==old['refused']+len(old['survived'])==40
            for edit in old['survived']:
                assert any(item['file']==name and [item[k] for k in ('line','was','became')]==edit
                           for item in equivalents),edit
            files[name]=old
            continue
        source=(root/name).read_bytes()
        checks=(root/'check.txt').read_bytes()
        assert source==(group/name).read_bytes() and checks==join(file).encode(),name
        with (work/(file+'.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==40
        sample=[]
        survived=[]
        for row in rows:
            assert row['file']==name and row['result'] in ('refused','SURVIVED'),row
            edit=[row[k] for k in ('line','was','became')]
            sample.append(edit+[row['result']])
            if row['result']=='SURVIVED':
                assert any(all(row[k]==item[k] for k in ('file','line','was','became'))
                           for item in equivalents),row
                survived.append(edit)
        files[name]=dict(compiler_pin=(root/'compiler-pin').read_text().strip(),source_sha256=digest(source),tests_sha256=digest(checks),
                         sample_sha256=digest(json.dumps(sample).encode()),
                         seeded=len(rows),refused=len(rows)-len(survived),survived=survived)
    report=dict(seed=1,vectors_sha256=digest((work/'vectors.txt').read_bytes()),files=files)
    (work/'mutation-scan.json').write_text(json.dumps(report,indent=2)+'\n')
    print('kmutate:',sum(f['refused'] for f in files.values()),'refused of',
          sum(f['seeded'] for f in files.values()),'across',len(files),'files')
